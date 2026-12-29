//! The CDN hosts streams are served from, and which of them can be reached.

use super::models::{StreamBundle, StreamEntry};
use super::session::RezkaSession;
use reqwest::header::{CONTENT_TYPE, RANGE, REFERER};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Direct stream balancers that redirect straight to origin storage nodes.
/// Distinct-IP hosts come first (`.cc`, `.one`, then `.club`/`.top`/`.link`,
/// which share one IP) so failover tries independent servers before aliases.
const DIRECT_HOSTS: [&str; 5] = [
    "stream.voidboost.cc",
    "stream.voidboost.one",
    "stream.voidboost.club",
    "stream.voidboost.top",
    "stream.voidboost.link",
];

/// Hosts that serve the same files under the same paths, ordered with direct
/// origin balancers ahead of reverse-proxy relays. The provider names a proxy
/// host (`prx-ams.ukrtelcdn.net`), which adds an extra hop and carries much
/// lower throughput than direct balancers when those are reachable.
pub(super) const HOSTS: [&str; 13] = [
    "stream.voidboost.cc",
    "stream.voidboost.one",
    "stream.voidboost.club",
    "stream.voidboost.top",
    "stream.voidboost.link",
    "prx2-ams.ukrtelcdn.net",
    "prx-ams.ukrtelcdn.net",
    "prx4-cogent.ukrtelcdn.net",
    "prx5-cogent.ukrtelcdn.net",
    "prx6-cogent.ukrtelcdn.net",
    "prx3-cogent.ukrtelcdn.net",
    "prx2-cogent.ukrtelcdn.net",
    "prx-cogent.ukrtelcdn.net",
];

/// Aliases sharing the same IP as `stream.voidboost.club`. Probing them in
/// parallel with `.club` triggers per-IP SYN rate limiting, so background
/// checks stagger them and parallel races pick at most one of the three.
const SHARED_DIRECT_ALIASES: [&str; 2] = ["stream.voidboost.top", "stream.voidboost.link"];

/// How long a host gets to start answering before it counts as down.
const TIMEOUT: Duration = Duration::from_secs(4);

/// Delay between staggered probes to hosts sharing one IP during background checks.
const STAGGER_DELAY: Duration = Duration::from_secs(1);

/// Maximum time to wait for a direct balancer after a proxy already answered
/// during a race, preventing blocked networks from waiting out full timeouts.
const DIRECT_GRACE: Duration = Duration::from_millis(1_500);

/// How long a check of every host is trusted before the next one is due.
const CHECK_INTERVAL: Duration = Duration::from_secs(10 * 60);

/// What is known about the hosts, shared by every stream fetched.
#[derive(Default)]
struct Health {
    /// Hosts that did not answer when last asked. They are still tried, but
    /// playback no longer waits for them to time out.
    down: HashSet<String>,
    /// How long each host took to answer the last check of every host.
    latency: HashMap<String, Duration>,
    /// Last direct origin confirmed to serve a stream, probed first on later
    /// fetches to keep a single warm keep-alive path.
    preferred: Option<String>,
    /// When the last check of every host finished.
    checked: Option<Instant>,
    checking: bool,
}

static HEALTH: LazyLock<Mutex<Health>> = LazyLock::new(Mutex::default);

/// Shared CDN HTTP client with connection pooling and fixed timeouts, built once
/// instead of re-initializing TLS root certificates on every stream fetch.
static SHARED_CLIENT: LazyLock<Option<reqwest::Client>> = LazyLock::new(|| {
    reqwest::Client::builder()
        .user_agent(super::session::DEFAULT_USER_AGENT)
        .connect_timeout(TIMEOUT)
        .timeout(TIMEOUT)
        .build()
        .map_err(|error| log::warn!("Could not build the CDN client: {}", error))
        .ok()
});

fn lock(health: &Mutex<Health>) -> MutexGuard<'_, Health> {
    health.lock().unwrap_or_else(PoisonError::into_inner)
}

fn shared_client() -> Option<reqwest::Client> {
    SHARED_CLIENT.clone()
}

fn url_origin(url: &str) -> String {
    url::Url::parse(url)
        .map(|url| url.origin().ascii_serialization())
        .unwrap_or_default()
}

fn is_direct_host(host: &str) -> bool {
    DIRECT_HOSTS.contains(&host)
}

fn is_known_host(host: &str) -> bool {
    HOSTS.contains(&host) || (host.starts_with("prx") && host.ends_with(".ukrtelcdn.net"))
}

fn is_direct_origin(origin: &str) -> bool {
    let rest = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))
        .unwrap_or(origin);
    let host = rest.split(':').next().unwrap_or(rest);
    is_direct_host(host)
}

fn is_shared_direct_origin(origin: &str) -> bool {
    origin.ends_with("://stream.voidboost.club")
        || origin.ends_with("://stream.voidboost.top")
        || origin.ends_with("://stream.voidboost.link")
}

/// Splits a normalized HTTP(S) URL on a known CDN host into `(prefix, host, suffix)`
/// without allocating a parsed `url::Url`.
fn split_known_host(url: &str) -> Option<(&str, &str, &str)> {
    let scheme_end = if url.starts_with("https://") {
        8
    } else if url.starts_with("http://") {
        7
    } else {
        return None;
    };
    let rest = &url[scheme_end..];
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..host_end];
    if !is_known_host(host) {
        return None;
    }
    let suffix = &rest[host_end..];
    if suffix.contains("..") || suffix.bytes().any(|b| b <= b' ' || b == b'\\') {
        return None;
    }
    Some((&url[..scheme_end], host, suffix))
}

fn push_split_mirrors(
    prefix: &str,
    own_host: &str,
    suffix: &str,
    all: &mut Vec<String>,
    mut seen: Option<&mut HashSet<String>>,
) {
    for host in HOSTS {
        if host == own_host {
            continue;
        }
        let mut mirror = String::with_capacity(prefix.len() + host.len() + suffix.len());
        mirror.push_str(prefix);
        mirror.push_str(host);
        mirror.push_str(suffix);
        match seen.as_deref_mut() {
            Some(set) => {
                if set.insert(mirror.clone()) {
                    all.push(mirror);
                }
            }
            None => all.push(mirror),
        }
    }
}

fn push_mirrors_for(url: &str, all: &mut Vec<String>, mut seen: Option<&mut HashSet<String>>) {
    if let Some((prefix, own_host, suffix)) = split_known_host(url) {
        push_split_mirrors(prefix, own_host, suffix, all, seen);
        return;
    }
    let Ok(parsed) = url::Url::parse(url) else {
        return;
    };
    let Some(own_host) = parsed.host_str().filter(|host| is_known_host(host)) else {
        return;
    };
    for host in HOSTS.into_iter().filter(|host| *host != own_host) {
        let mut mirror = parsed.clone();
        if mirror.set_host(Some(host)).is_err() {
            continue;
        }
        let mirror = String::from(mirror);
        match seen.as_deref_mut() {
            Some(set) => {
                if set.insert(mirror.clone()) {
                    all.push(mirror);
                }
            }
            None => all.push(mirror),
        }
    }
}

/// Returns split `(prefix, host, suffix)` parts when every input URL is a
/// distinct known-host template whose mirror expansion cannot collide.
fn split_distinct_templates(urls: &[String]) -> Option<Vec<(&str, &str, &str)>> {
    let mut parts = Vec::with_capacity(urls.len());
    for url in urls {
        let (prefix, own_host, suffix) = split_known_host(url)?;
        if parts.iter().any(|&(p, _, s)| p == prefix && s == suffix) {
            return None;
        }
        parts.push((prefix, own_host, suffix));
    }
    Some(parts)
}

/// Follows `urls` with the same files on every other known host, so a player
/// that cannot reach the provider's choice has somewhere to go next.
pub(super) fn with_mirrors(urls: Vec<String>) -> Vec<String> {
    if urls.len() <= 1 {
        let mut all = Vec::with_capacity(urls.len().saturating_mul(HOSTS.len()));
        if let Some(first) = urls.into_iter().next() {
            all.push(first);
            let primary = all[0].clone();
            push_mirrors_for(&primary, &mut all, None);
        }
        return all;
    }

    if let Some(parts) = split_distinct_templates(&urls) {
        let mut all = Vec::with_capacity(urls.len().saturating_mul(HOSTS.len()));
        all.extend(urls.iter().cloned());
        for (prefix, own_host, suffix) in parts {
            push_split_mirrors(prefix, own_host, suffix, &mut all, None);
        }
        return all;
    }

    let mut all = Vec::with_capacity(urls.len().saturating_mul(HOSTS.len()));
    let mut seen = HashSet::with_capacity(urls.len().saturating_mul(HOSTS.len()));
    for url in &urls {
        if seen.insert(url.clone()) {
            all.push(url.clone());
        }
    }
    for url in &urls {
        push_mirrors_for(url, &mut all, Some(&mut seen));
    }
    all
}

/// Starts checking every host in the background, unless a check is running
/// or the last one is recent enough. Does nothing outside a Tokio runtime.
pub(super) fn check_if_due() {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    if !claim_check(&mut lock(&HEALTH), Instant::now()) {
        return;
    }
    let Some(client) = shared_client() else {
        lock(&HEALTH).checking = false;
        return;
    };
    let primary: Vec<String> = HOSTS
        .into_iter()
        .filter(|host| !SHARED_DIRECT_ALIASES.contains(host))
        .map(|host| format!("https://{host}"))
        .collect();
    let staggered: Vec<String> = SHARED_DIRECT_ALIASES
        .into_iter()
        .map(|host| format!("https://{host}"))
        .collect();
    runtime.spawn(async move {
        check_with_stagger(&client, &primary, &staggered, STAGGER_DELAY, &HEALTH).await;
    });
}

/// Marks a check as running if one is due, and says whether it was.
fn claim_check(health: &mut Health, now: Instant) -> bool {
    let recent = health
        .checked
        .is_some_and(|checked| now.duration_since(checked) < CHECK_INTERVAL);
    if health.checking || recent {
        return false;
    }
    health.checking = true;
    true
}

async fn probe_origin(client: &reqwest::Client, origin: &str) -> Option<Duration> {
    let started = Instant::now();
    let answered = client.get(origin).send().await.is_ok();
    answered.then(|| started.elapsed())
}

fn record_probe(health: &mut Health, origin: String, latency: Option<Duration>) {
    match latency {
        Some(latency) => {
            health.down.remove(&origin);
            health.latency.insert(origin, latency);
        }
        None => {
            health.latency.remove(&origin);
            if health.preferred.as_deref() == Some(origin.as_str()) {
                health.preferred = None;
            }
            health.down.insert(origin);
        }
    }
}

/// Asks every host for its front page. No stream is at hand to ask for, so
/// this only shows which hosts can be reached and how fast; whether one
/// serves a given file is still settled when it is played.
#[cfg(test)]
async fn check(client: &reqwest::Client, origins: &[String], health: &Mutex<Health>) {
    check_with_stagger(client, origins, &[], Duration::ZERO, health).await;
}

async fn check_with_stagger(
    client: &reqwest::Client,
    primary: &[String],
    staggered: &[String],
    stagger_delay: Duration,
    health: &Mutex<Health>,
) {
    let mut probes = tokio::task::JoinSet::new();
    for origin in primary {
        let client = client.clone();
        let origin = origin.clone();
        probes.spawn(async move {
            let latency = probe_origin(&client, &origin).await;
            (origin, latency)
        });
    }
    let results = probes.join_all().await;
    {
        let mut guard = lock(health);
        for (origin, latency) in results {
            record_probe(&mut guard, origin, latency);
        }
    }

    for origin in staggered {
        if !stagger_delay.is_zero() {
            tokio::time::sleep(stagger_delay).await;
        }
        let latency = probe_origin(client, origin).await;
        record_probe(&mut lock(health), origin.clone(), latency);
    }

    let mut guard = lock(health);
    log::debug!("CDN hosts down: {:?}", guard.down);
    guard.checked = Some(Instant::now());
    guard.checking = false;
}

/// Puts a reachable direct balancer (or fallback proxy when direct hosts are
/// unavailable) at the front of every stream's URLs, followed by remaining
/// healthy direct hosts, then healthy proxies, and known-down hosts last.
pub(super) async fn prefer_reachable(session: &RezkaSession, bundle: &mut StreamBundle) {
    check_if_due();
    let Some(client) = shared_client() else {
        return;
    };
    promote_reachable(&client, session.referer(), &HEALTH, &mut bundle.streams).await;
}

async fn promote_reachable(
    client: &reqwest::Client,
    referer: &str,
    health: &Mutex<Health>,
    streams: &mut [StreamEntry],
) {
    promote_reachable_with(
        client,
        referer,
        health,
        streams,
        DIRECT_GRACE,
        is_direct_origin,
    )
    .await;
}

struct ProbeContext<'a, F> {
    client: &'a reqwest::Client,
    referer: &'a str,
    health: &'a Mutex<Health>,
    direct_grace: Duration,
    is_direct: F,
}

async fn promote_reachable_with(
    client: &reqwest::Client,
    referer: &str,
    health: &Mutex<Health>,
    streams: &mut [StreamEntry],
    direct_grace: Duration,
    is_direct: impl Fn(&str) -> bool,
) {
    // Every quality lives on the same hosts, so one of them speaks for all;
    // premium ones may refuse an account without a subscription.
    let Some(entry) = streams
        .iter()
        .filter(|entry| entry.urls.len() > 1)
        .min_by_key(|entry| entry.is_premium)
    else {
        return;
    };
    // One request per host is enough to tell whether it serves the stream.
    let mut origins = HashSet::new();
    let candidates: Vec<String> = entry
        .urls
        .iter()
        .filter(|url| origins.insert(url_origin(url)))
        .cloned()
        .collect();
    if candidates.len() < 2 {
        return;
    }
    let ctx = ProbeContext {
        client,
        referer,
        health,
        direct_grace,
        is_direct,
    };
    let Some(index) = ctx.select_reachable(&candidates).await else {
        log::warn!("No stream host answered; keeping the provider's order");
        return;
    };
    let chosen_origin = url_origin(&candidates[index]);
    if index > 0 {
        log::info!(
            "Stream host {} replaced with {}",
            url_origin(&candidates[0]),
            chosen_origin
        );
    }
    reorder_streams(streams, &chosen_origin, health, &ctx.is_direct);
}

fn reorder_streams(
    streams: &mut [StreamEntry],
    chosen_origin: &str,
    health: &Mutex<Health>,
    is_direct: &impl Fn(&str) -> bool,
) {
    let (down, latency) = {
        let guard = lock(health);
        (guard.down.clone(), guard.latency.clone())
    };
    for entry in streams.iter_mut() {
        // Stable sort preserves the provider's format order within each host.
        entry.urls.sort_by_cached_key(|url| {
            let origin = url_origin(url);
            let group = if origin == chosen_origin {
                0
            } else if down.contains(&origin) {
                3
            } else if is_direct(&origin) {
                1
            } else {
                2
            };
            (
                group,
                latency.get(&origin).copied().unwrap_or(Duration::MAX),
            )
        });
    }
}

async fn probe_url(client: &reqwest::Client, referer: &str, url: &str) -> bool {
    // A host blocked on the way answers with a web page, not the file.
    client
        .get(url)
        .header(REFERER, referer)
        .header(RANGE, "bytes=0-0")
        .send()
        .await
        .is_ok_and(|response| {
            let is_page = response
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value.starts_with("text/html"));
            response.status().is_success() && !is_page
        })
}

fn mark_origin_down(health: &Mutex<Health>, origin: &str) {
    let mut guard = lock(health);
    if guard.preferred.as_deref() == Some(origin) {
        guard.preferred = None;
    }
    guard.down.insert(origin.to_owned());
}

fn mark_origin_up(health: &Mutex<Health>, origin: &str, direct: bool) {
    let mut guard = lock(health);
    guard.down.remove(origin);
    if direct {
        guard.preferred = Some(origin.to_owned());
    }
}

fn filter_parallel_indices(candidates: &[String], indices: Vec<usize>) -> Vec<usize> {
    let mut seen_shared_direct = false;
    indices
        .into_iter()
        .filter(|&idx| {
            if !is_shared_direct_origin(&url_origin(&candidates[idx])) {
                return true;
            }
            if seen_shared_direct {
                return false;
            }
            seen_shared_direct = true;
            true
        })
        .collect()
}

fn remaining_wave_indices(candidates: &[String], tried: &[usize]) -> Vec<usize> {
    let tried_set: HashSet<usize> = tried.iter().copied().collect();
    let tried_shared_direct = tried
        .iter()
        .any(|&idx| is_shared_direct_origin(&url_origin(&candidates[idx])));
    let rest: Vec<usize> = (0..candidates.len())
        .filter(|idx| {
            !tried_set.contains(idx)
                && !(tried_shared_direct && is_shared_direct_origin(&url_origin(&candidates[*idx])))
        })
        .collect();
    filter_parallel_indices(candidates, rest)
}

struct ProbeOutcome {
    index: usize,
    origin: String,
    direct: bool,
    answered: bool,
}

impl<F: Fn(&str) -> bool> ProbeContext<'_, F> {
    fn select_direct_candidate(&self, candidates: &[String], health: &Health) -> Option<usize> {
        let eligible = |idx: usize| {
            let origin = url_origin(&candidates[idx]);
            (self.is_direct)(&origin) && !health.down.contains(&origin)
        };
        if let Some(idx) = health.preferred.as_deref().and_then(|preferred| {
            (0..candidates.len())
                .find(|&idx| eligible(idx) && url_origin(&candidates[idx]) == preferred)
        }) {
            return Some(idx);
        }
        (0..candidates.len())
            .filter(|&idx| eligible(idx))
            .min_by_key(|&idx| {
                let origin = url_origin(&candidates[idx]);
                health
                    .latency
                    .get(&origin)
                    .copied()
                    .unwrap_or(Duration::MAX)
            })
    }

    async fn select_reachable(&self, candidates: &[String]) -> Option<usize> {
        let first_origin = url_origin(&candidates[0]);
        let first_is_direct = (self.is_direct)(&first_origin);
        let (direct_pick, warm, first_known_down) = {
            let guard = lock(self.health);
            let pick = self.select_direct_candidate(candidates, &guard);
            let warm = guard.preferred.is_some() || guard.checked.is_some();
            let first_down = guard.down.contains(&first_origin);
            (pick, warm, first_down)
        };

        if !first_is_direct {
            if let Some(direct_idx) = direct_pick {
                return self
                    .probe_direct_over_proxy(candidates, direct_idx, warm)
                    .await;
            }
        }

        if !first_known_down {
            if probe_url(self.client, self.referer, &candidates[0]).await {
                mark_origin_up(self.health, &first_origin, first_is_direct);
                return Some(0);
            }
            mark_origin_down(self.health, &first_origin);
        }

        let start = usize::from(!first_known_down);
        let rest = filter_parallel_indices(candidates, (start..candidates.len()).collect());
        self.race_candidates(candidates, rest).await
    }

    async fn probe_direct_over_proxy(
        &self,
        candidates: &[String],
        direct_idx: usize,
        warm: bool,
    ) -> Option<usize> {
        if warm {
            let direct_origin = url_origin(&candidates[direct_idx]);
            if probe_url(self.client, self.referer, &candidates[direct_idx]).await {
                mark_origin_up(self.health, &direct_origin, true);
                return Some(direct_idx);
            }
            mark_origin_down(self.health, &direct_origin);
            let rest: Vec<usize> = (0..candidates.len())
                .filter(|&idx| idx != direct_idx)
                .collect();
            return self
                .race_candidates(candidates, filter_parallel_indices(candidates, rest))
                .await;
        }

        // Cold start before startup check finishes: race distinct-IP direct hosts
        // against the provider's proxy so blocked networks fall back within
        // `direct_grace` instead of waiting out serial timeouts.
        let down = lock(self.health).down.clone();
        let cold_raw: Vec<usize> = (0..candidates.len())
            .filter(|&idx| {
                idx == 0 || {
                    let origin = url_origin(&candidates[idx]);
                    (self.is_direct)(&origin) && !down.contains(&origin)
                }
            })
            .collect();
        let cold = filter_parallel_indices(candidates, cold_raw);
        if let Some(winner) = self.race_candidates(candidates, cold.clone()).await {
            return Some(winner);
        }

        let rest = remaining_wave_indices(candidates, &cold);
        self.race_candidates(candidates, rest).await
    }

    fn spawn_probes(
        &self,
        candidates: &[String],
        indices: Vec<usize>,
    ) -> (tokio::task::JoinSet<ProbeOutcome>, HashSet<String>) {
        let mut probes = tokio::task::JoinSet::new();
        let mut pending_direct = HashSet::new();
        for index in indices {
            let origin = url_origin(&candidates[index]);
            let direct = (self.is_direct)(&origin);
            if direct {
                pending_direct.insert(origin.clone());
            }
            let client = self.client.clone();
            let referer = self.referer.to_string();
            let url = candidates[index].clone();
            probes.spawn(async move {
                let answered = probe_url(&client, &referer, &url).await;
                ProbeOutcome {
                    index,
                    origin,
                    direct,
                    answered,
                }
            });
        }
        (probes, pending_direct)
    }

    async fn race_candidates(&self, candidates: &[String], indices: Vec<usize>) -> Option<usize> {
        if indices.is_empty() {
            return None;
        }
        let (mut probes, mut pending_direct) = self.spawn_probes(candidates, indices);
        let mut best_proxy: Option<usize> = None;
        let mut grace_deadline: Option<tokio::time::Instant> = None;

        loop {
            let next = match grace_deadline {
                Some(deadline) => tokio::select! {
                    res = probes.join_next() => res,
                    () = tokio::time::sleep_until(deadline) => {
                        for origin in &pending_direct {
                            mark_origin_down(self.health, origin);
                        }
                        return best_proxy;
                    }
                },
                None => probes.join_next().await,
            };
            let Some(result) = next else {
                return best_proxy;
            };
            let Ok(outcome) = result else {
                continue;
            };
            if let Some(winner) = self.handle_race_outcome(
                outcome,
                &mut pending_direct,
                &mut best_proxy,
                &mut grace_deadline,
            ) {
                return Some(winner);
            }
        }
    }

    fn handle_race_outcome(
        &self,
        outcome: ProbeOutcome,
        pending_direct: &mut HashSet<String>,
        best_proxy: &mut Option<usize>,
        grace_deadline: &mut Option<tokio::time::Instant>,
    ) -> Option<usize> {
        if outcome.direct {
            pending_direct.remove(&outcome.origin);
            if outcome.answered {
                mark_origin_up(self.health, &outcome.origin, true);
                return Some(outcome.index);
            }
            mark_origin_down(self.health, &outcome.origin);
            return pending_direct.is_empty().then_some(*best_proxy).flatten();
        }
        if outcome.answered {
            mark_origin_up(self.health, &outcome.origin, false);
            if pending_direct.is_empty() {
                return Some(outcome.index);
            }
            best_proxy.get_or_insert(outcome.index);
            grace_deadline.get_or_insert_with(|| tokio::time::Instant::now() + self.direct_grace);
        } else if outcome.index == 0 {
            mark_origin_down(self.health, &outcome.origin);
        }
        None
    }
}

#[cfg(test)]
mod tests;
