//! The CDN hosts streams are served from, and which of them can be reached.

use super::models::{StreamBundle, StreamEntry};
use super::session::RezkaSession;
use reqwest::header::{CONTENT_TYPE, RANGE, REFERER};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Hosts that serve the same files under the same paths. The provider names
/// one of them for every stream and offers no alternative, and when that one
/// stops answering the files are still there on the others.
const HOSTS: [&str; 11] = [
    "prx-cogent.ukrtelcdn.net",
    "prx2-cogent.ukrtelcdn.net",
    "prx3-cogent.ukrtelcdn.net",
    "prx4-cogent.ukrtelcdn.net",
    "prx5-cogent.ukrtelcdn.net",
    "prx6-cogent.ukrtelcdn.net",
    "prx-ams.ukrtelcdn.net",
    "stream.voidboost.cc",
    "stream.voidboost.top",
    "stream.voidboost.link",
    "stream.voidboost.club",
];

/// How long a host gets to start answering before it counts as down.
const TIMEOUT: Duration = Duration::from_secs(4);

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
    if !HOSTS.contains(&host) {
        return None;
    }
    let suffix = &rest[host_end..];
    if suffix.contains("..") || suffix.bytes().any(|b| b <= b' ' || b == b'\\') {
        return None;
    }
    Some((&url[..scheme_end], host, suffix))
}

fn push_mirrors_for(url: &str, all: &mut Vec<String>, mut seen: Option<&mut HashSet<String>>) {
    if let Some((prefix, own_host, suffix)) = split_known_host(url) {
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
        return;
    }
    let Ok(parsed) = url::Url::parse(url) else {
        return;
    };
    let Some(own_host) = parsed.host_str().filter(|host| HOSTS.contains(host)) else {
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

    // Check whether all input URLs have distinct (prefix, suffix) pairs so
    // mirror expansion cannot collide and needs no HashSet.
    let mut split_inputs: Vec<Option<(&str, &str, &str)>> = Vec::with_capacity(urls.len());
    let mut distinct_templates = true;
    for url in &urls {
        let split = split_known_host(url);
        if let Some((prefix, _, suffix)) = split {
            if split_inputs
                .iter()
                .any(|prev| matches!(prev, Some((p, _, s)) if *p == prefix && *s == suffix))
            {
                distinct_templates = false;
            }
        } else {
            distinct_templates = false;
        }
        split_inputs.push(split);
    }

    if distinct_templates {
        let mut all = Vec::with_capacity(urls.len().saturating_mul(HOSTS.len()));
        all.extend(urls.iter().cloned());
        for (prefix, own_host, suffix) in split_inputs.into_iter().flatten() {
            for host in HOSTS {
                if host == own_host {
                    continue;
                }
                let mut mirror = String::with_capacity(prefix.len() + host.len() + suffix.len());
                mirror.push_str(prefix);
                mirror.push_str(host);
                mirror.push_str(suffix);
                all.push(mirror);
            }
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
pub(super) fn check_if_due(_user_agent: &str) {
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
    let origins = HOSTS.map(|host| format!("https://{host}"));
    runtime.spawn(async move { check(&client, &origins, &HEALTH).await });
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

/// Asks every host for its front page. No stream is at hand to ask for, so
/// this only shows which hosts can be reached and how fast; whether one
/// serves a given file is still settled when it is played.
async fn check(client: &reqwest::Client, origins: &[String], health: &Mutex<Health>) {
    let mut probes = tokio::task::JoinSet::new();
    for origin in origins {
        let request = client.get(origin);
        let origin = origin.clone();
        probes.spawn(async move {
            let started = Instant::now();
            let answered = request.send().await.is_ok();
            (origin, answered.then(|| started.elapsed()))
        });
    }
    let results = probes.join_all().await;

    let mut health = lock(health);
    for (origin, latency) in results {
        match latency {
            Some(latency) => {
                health.down.remove(&origin);
                health.latency.insert(origin, latency);
            }
            None => {
                health.latency.remove(&origin);
                health.down.insert(origin);
            }
        }
    }
    log::debug!("CDN hosts down: {:?}", health.down);
    health.checked = Some(Instant::now());
    health.checking = false;
}

/// Puts a host that serves the stream at the front of every stream's URLs,
/// the others after it from the fastest, and the ones known to be down last.
///
/// Players other than the Android one only ever see the first URL, so one on
/// a host that is down would fail however many alternatives follow it; the
/// Android one walks the rest in order, waiting out each host that is down.
pub(super) async fn prefer_reachable(session: &RezkaSession, bundle: &mut StreamBundle) {
    check_if_due(session.user_agent());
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
    let Some(index) = reachable_candidate(client, referer, health, &candidates).await else {
        log::warn!("No stream host answered; keeping the provider's order");
        return;
    };
    let origin = url_origin(&candidates[index]);
    if index > 0 {
        log::info!(
            "Stream host {} did not answer, playing from {}",
            url_origin(&candidates[0]),
            origin
        );
    }
    let (down, latency) = {
        let health = lock(health);
        (health.down.clone(), health.latency.clone())
    };
    for entry in streams.iter_mut() {
        // A stable sort, so the provider's order holds among equals.
        entry.urls.sort_by_cached_key(|url| {
            let url_origin = url_origin(url);
            let group = if url_origin == origin {
                0
            } else if down.contains(&url_origin) {
                2
            } else {
                1
            };
            (
                group,
                latency.get(&url_origin).copied().unwrap_or(Duration::MAX),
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

/// Picks the candidate playback should start from: the first one whenever
/// it answers, since that is the provider's choice, and otherwise whichever
/// of the rest answered first.
///
/// When the first host is not known down, probe it alone first so the common
/// healthy case sends one keep-alive request instead of opening 11 parallel
/// TLS connections across every mirror. When it is already marked down (or
/// fails its probe), race the fallback mirrors in parallel.
async fn reachable_candidate(
    client: &reqwest::Client,
    referer: &str,
    health: &Mutex<Health>,
    candidates: &[String],
) -> Option<usize> {
    let first_origin = url_origin(&candidates[0]);
    let first_known_down = lock(health).down.contains(&first_origin);

    if !first_known_down {
        if probe_url(client, referer, &candidates[0]).await {
            return Some(0);
        }
        lock(health).down.insert(first_origin.clone());
    }

    let mut probes = tokio::task::JoinSet::new();
    let start = if first_known_down { 0 } else { 1 };
    for (index, url) in candidates.iter().enumerate().skip(start) {
        let client = client.clone();
        let referer = referer.to_string();
        let url = url.clone();
        probes.spawn(async move { (index, probe_url(&client, &referer, &url).await) });
    }

    while let Some(result) = probes.join_next().await {
        let Ok((index, answered)) = result else {
            continue;
        };
        if index == 0 {
            if answered {
                lock(health).down.remove(&first_origin);
                return Some(0);
            }
            lock(health).down.insert(first_origin.clone());
        } else if answered {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests;
