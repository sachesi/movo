use super::super::models::StreamEntry;
use super::super::test_support::{read_request, respond};
use super::{
    check, claim_check, filter_parallel_indices, promote_reachable, promote_reachable_with,
    remaining_wave_indices, with_mirrors,
};
use super::{Health, CHECK_INTERVAL, HOSTS};
use std::collections::{HashMap, HashSet};
use std::net::TcpListener;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[test]
fn offers_a_url_on_every_other_known_host() {
    let urls = with_mirrors(vec![
        "https://prx-ams.ukrtelcdn.net/s/a/720.mp4:hls:manifest.m3u8".to_string(),
        "https://prx-ams.ukrtelcdn.net/s/a/720.mp4".to_string(),
    ]);

    assert_eq!(
        &urls[..2],
        [
            "https://prx-ams.ukrtelcdn.net/s/a/720.mp4:hls:manifest.m3u8",
            "https://prx-ams.ukrtelcdn.net/s/a/720.mp4",
        ]
    );
    assert_eq!(urls.len(), 2 * HOSTS.len());
    assert!(urls.contains(&"https://stream.voidboost.cc/s/a/720.mp4:hls:manifest.m3u8".to_string()));
    assert!(urls.contains(&"https://prx-cogent.ukrtelcdn.net/s/a/720.mp4".to_string()));
}

#[test]
fn leaves_urls_on_other_hosts_alone() {
    let urls = with_mirrors(vec!["https://cdn.example.com/720.mp4".to_string()]);
    assert_eq!(urls, ["https://cdn.example.com/720.mp4"]);
}

#[test]
fn with_mirrors_deduplicates_repeated_primary_and_mirror_urls() {
    let a = "https://prx-ams.ukrtelcdn.net/s/a/720.mp4".to_string();
    let b = "https://stream.voidboost.cc/s/a/720.mp4".to_string();
    let urls = with_mirrors(vec![a.clone(), b.clone(), a.clone()]);
    assert_eq!(&urls[..2], [a.as_str(), b.as_str()]);
    let unique: HashSet<&String> = urls.iter().collect();
    assert_eq!(unique.len(), urls.len());
    assert_eq!(urls.len(), HOSTS.len());
}

#[test]
fn checks_again_only_once_the_last_check_is_old() {
    let now = Instant::now();
    let mut health = Health::default();
    assert!(claim_check(&mut health, now));
    assert!(!claim_check(&mut health, now), "a check is running");

    health.checking = false;
    health.checked = Some(now);
    assert!(!claim_check(&mut health, now + CHECK_INTERVAL / 2));
    assert!(claim_check(&mut health, now + CHECK_INTERVAL));
}

/// A host that answers every request with a success.
fn live_host() -> String {
    serving("video/mp4", Duration::ZERO)
}

/// A host that answers every request with a success after `delay`.
fn slow_host(delay: Duration) -> String {
    serving("video/mp4", delay)
}

fn serving(content_type: &'static str, delay: Duration) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            read_request(&mut stream);
            std::thread::sleep(delay);
            respond(&mut stream, content_type, "x");
        }
    });
    origin
}

/// A host nothing is listening on.
fn dead_host() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    format!("http://{}", listener.local_addr().unwrap())
}

fn entry(quality: &str, hosts: &[&str]) -> StreamEntry {
    StreamEntry {
        quality: quality.to_string(),
        is_premium: false,
        urls: hosts
            .iter()
            .map(|host| format!("{host}/{quality}.mp4"))
            .collect(),
    }
}

fn down(hosts: &[&str]) -> Mutex<Health> {
    Mutex::new(Health {
        down: hosts.iter().map(|host| host.to_string()).collect(),
        ..Health::default()
    })
}

async fn promote(health: &Mutex<Health>, streams: &mut [StreamEntry]) {
    promote_reachable(
        &reqwest::Client::new(),
        "https://hdrzk.org",
        health,
        streams,
    )
    .await;
}

#[tokio::test]
async fn check_marks_hosts_down_and_times_the_rest() {
    let (dead, live) = (dead_host(), live_host());
    let health = down(&[&live]);
    {
        let mut health = health.lock().unwrap();
        health.checking = true;
    }

    check(
        &reqwest::Client::new(),
        &[dead.clone(), live.clone()],
        &health,
    )
    .await;

    let health = health.lock().unwrap();
    assert_eq!(health.down, HashSet::from([dead]));
    assert!(health.latency.contains_key(&live));
    assert!(health.checked.is_some());
    assert!(!health.checking);
}

#[tokio::test]
async fn plays_from_a_host_that_answers_when_the_first_does_not() {
    let (dead, live) = (dead_host(), live_host());
    let health = Mutex::default();
    let mut streams = vec![
        entry("1080p", &[&dead, &live]),
        entry("720p", &[&dead, &live]),
    ];

    promote(&health, &mut streams).await;

    for stream in &streams {
        assert_eq!(stream.urls[0], format!("{live}/{}.mp4", stream.quality));
        assert_eq!(stream.urls[1], format!("{dead}/{}.mp4", stream.quality));
    }
    assert!(health.lock().unwrap().down.contains(&dead));
}

#[tokio::test]
async fn keeps_the_providers_host_while_it_answers() {
    let (first, second) = (live_host(), live_host());
    let health = Mutex::default();
    let mut streams = vec![entry("720p", &[&first, &second])];

    promote(&health, &mut streams).await;

    assert_eq!(streams[0].urls[0], format!("{first}/720p.mp4"));
}

#[tokio::test]
async fn keeps_the_order_when_no_host_answers() {
    let (first, second) = (dead_host(), dead_host());
    let health = Mutex::default();
    let mut streams = vec![entry("720p", &[&first, &second])];

    promote(&health, &mut streams).await;

    assert_eq!(streams[0].urls[0], format!("{first}/720p.mp4"));
}

#[tokio::test]
async fn falls_back_to_faster_hosts_first_and_to_hosts_that_are_down_last() {
    let (dead, live) = (dead_host(), live_host());
    let slower = slow_host(Duration::from_secs(1));
    let faster = slow_host(Duration::from_secs(1));
    let health = Mutex::new(Health {
        latency: HashMap::from([
            (slower.clone(), Duration::from_millis(50)),
            (faster.clone(), Duration::from_millis(10)),
        ]),
        ..Health::default()
    });
    let mut streams = vec![entry("720p", &[&dead, &slower, &faster, &live])];

    promote(&health, &mut streams).await;

    assert_eq!(
        streams[0].urls,
        [
            format!("{live}/720p.mp4"),
            format!("{faster}/720p.mp4"),
            format!("{slower}/720p.mp4"),
            format!("{dead}/720p.mp4"),
        ]
    );
}

#[tokio::test]
async fn takes_a_host_answering_with_a_web_page_for_down() {
    let (page, live) = (
        serving("text/html; charset=utf-8", Duration::ZERO),
        live_host(),
    );
    let health = Mutex::default();
    let mut streams = vec![entry("720p", &[&page, &live])];

    promote(&health, &mut streams).await;

    assert_eq!(streams[0].urls[0], format!("{live}/720p.mp4"));
}

#[tokio::test]
async fn stops_waiting_for_a_host_that_did_not_answer_before() {
    let (slow, live) = (slow_host(Duration::from_secs(1)), live_host());
    let health = down(&[&slow]);
    let mut streams = vec![entry("720p", &[&slow, &live])];

    promote(&health, &mut streams).await;

    assert_eq!(streams[0].urls[0], format!("{live}/720p.mp4"));
}

#[tokio::test]
async fn trusts_a_host_again_once_it_answers() {
    let (first, second) = (live_host(), dead_host());
    let health = down(&[&first]);
    let mut streams = vec![entry("720p", &[&first, &second])];

    promote(&health, &mut streams).await;

    assert_eq!(streams[0].urls[0], format!("{first}/720p.mp4"));
    assert!(health.lock().unwrap().down.is_empty());
}

#[test]
fn expands_unknown_ukrtelcdn_proxy_and_orders_direct_mirrors_first() {
    let urls = with_mirrors(vec!["https://prx.ukrtelcdn.net/s/a/720.mp4".to_string()]);

    assert_eq!(urls[0], "https://prx.ukrtelcdn.net/s/a/720.mp4");
    assert_eq!(urls[1], "https://stream.voidboost.cc/s/a/720.mp4");
    assert!(urls.contains(&"https://stream.voidboost.one/s/a/720.mp4".to_string()));
    assert!(urls.contains(&"https://prx2-ams.ukrtelcdn.net/s/a/720.mp4".to_string()));
    let direct_pos = urls
        .iter()
        .position(|url| url.starts_with("https://stream.voidboost.one/"))
        .unwrap();
    let proxy_pos = urls
        .iter()
        .position(|url| url.starts_with("https://prx-ams.ukrtelcdn.net/"))
        .unwrap();
    assert!(direct_pos < proxy_pos);
}

#[tokio::test]
async fn prefers_direct_host_over_working_proxy_within_grace() {
    let proxy = live_host();
    let direct = slow_host(Duration::from_millis(60));
    let health = Mutex::default();
    let mut streams = vec![
        entry("1080p", &[&proxy, &direct]),
        entry("720p", &[&proxy, &direct]),
    ];

    promote_reachable_with(
        &reqwest::Client::new(),
        "https://hdrzk.org",
        &health,
        &mut streams,
        Duration::from_millis(400),
        |origin| origin == direct,
    )
    .await;

    for stream in &streams {
        assert_eq!(stream.urls[0], format!("{direct}/{}.mp4", stream.quality));
        assert_eq!(stream.urls[1], format!("{proxy}/{}.mp4", stream.quality));
    }
    assert_eq!(
        health.lock().unwrap().preferred.as_deref(),
        Some(direct.as_str())
    );
}

#[tokio::test]
async fn falls_back_to_proxy_when_direct_exceeds_grace_and_marks_direct_down() {
    let proxy = live_host();
    let stalled_direct = slow_host(Duration::from_millis(500));
    let health = Mutex::default();
    let mut streams = vec![entry("720p", &[&proxy, &stalled_direct])];

    promote_reachable_with(
        &reqwest::Client::new(),
        "https://hdrzk.org",
        &health,
        &mut streams,
        Duration::from_millis(120),
        |origin| origin == stalled_direct,
    )
    .await;

    assert_eq!(streams[0].urls[0], format!("{proxy}/720p.mp4"));
    assert!(health.lock().unwrap().down.contains(&stalled_direct));
}

#[tokio::test]
async fn warm_direct_failure_fails_over_to_second_direct_before_proxy() {
    let proxy = live_host();
    let dead_direct = dead_host();
    let backup_direct = slow_host(Duration::from_millis(50));
    let health = Mutex::new(Health {
        preferred: Some(dead_direct.clone()),
        checked: Some(Instant::now()),
        ..Health::default()
    });
    let mut streams = vec![entry("720p", &[&proxy, &dead_direct, &backup_direct])];

    promote_reachable_with(
        &reqwest::Client::new(),
        "https://hdrzk.org",
        &health,
        &mut streams,
        Duration::from_millis(400),
        |origin| origin == dead_direct || origin == backup_direct,
    )
    .await;

    assert_eq!(streams[0].urls[0], format!("{backup_direct}/720p.mp4"));
    let guard = health.lock().unwrap();
    assert!(guard.down.contains(&dead_direct));
    assert_eq!(guard.preferred.as_deref(), Some(backup_direct.as_str()));
}

#[tokio::test]
async fn ranks_healthy_direct_fallbacks_ahead_of_lower_latency_proxies() {
    let proxy = live_host();
    let direct_primary = live_host();
    let direct_backup = live_host();
    let down_direct = dead_host();
    let health = Mutex::new(Health {
        down: HashSet::from([down_direct.clone()]),
        latency: HashMap::from([
            (proxy.clone(), Duration::from_millis(5)),
            (direct_primary.clone(), Duration::from_millis(40)),
            (direct_backup.clone(), Duration::from_millis(90)),
        ]),
        checked: Some(Instant::now()),
        ..Health::default()
    });
    let mut streams = vec![entry(
        "720p",
        &[&proxy, &down_direct, &direct_backup, &direct_primary],
    )];

    promote_reachable_with(
        &reqwest::Client::new(),
        "https://hdrzk.org",
        &health,
        &mut streams,
        Duration::from_millis(400),
        |origin| origin == direct_primary || origin == direct_backup || origin == down_direct,
    )
    .await;

    assert_eq!(
        streams[0].urls,
        [
            format!("{direct_primary}/720p.mp4"),
            format!("{direct_backup}/720p.mp4"),
            format!("{proxy}/720p.mp4"),
            format!("{down_direct}/720p.mp4"),
        ]
    );
}

#[test]
fn parallel_filter_keeps_at_most_one_shared_ip_voidboost_alias() {
    let candidates = vec![
        "https://prx-ams.ukrtelcdn.net/a.mp4".to_string(),
        "https://stream.voidboost.cc/a.mp4".to_string(),
        "https://stream.voidboost.one/a.mp4".to_string(),
        "https://stream.voidboost.club/a.mp4".to_string(),
        "https://stream.voidboost.top/a.mp4".to_string(),
        "https://stream.voidboost.link/a.mp4".to_string(),
    ];

    assert_eq!(
        filter_parallel_indices(&candidates, vec![0, 1, 2, 3, 4, 5]),
        vec![0, 1, 2, 3]
    );
    assert_eq!(
        filter_parallel_indices(&candidates, vec![0, 1, 2, 4, 5]),
        vec![0, 1, 2, 4]
    );
}

#[test]
fn remaining_wave_skips_shared_ip_aliases_when_wave_one_already_probed_that_ip() {
    let candidates = vec![
        "https://prx-ams.ukrtelcdn.net/a.mp4".to_string(),
        "https://stream.voidboost.cc/a.mp4".to_string(),
        "https://stream.voidboost.one/a.mp4".to_string(),
        "https://stream.voidboost.club/a.mp4".to_string(),
        "https://stream.voidboost.top/a.mp4".to_string(),
        "https://stream.voidboost.link/a.mp4".to_string(),
        "https://prx2-ams.ukrtelcdn.net/a.mp4".to_string(),
    ];

    assert_eq!(
        remaining_wave_indices(&candidates, &[0, 1, 2, 3]),
        vec![6],
        "wave 2 must not re-probe .top/.link after .club already failed on the same IP"
    );
    assert_eq!(
        remaining_wave_indices(&candidates, &[0, 1, 2]),
        vec![3, 6],
        "wave 2 keeps one shared-IP direct alias when wave 1 did not probe that IP"
    );
}
