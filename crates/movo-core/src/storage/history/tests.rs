use super::{now_utc, WatchHistory, WatchHistoryEntry};
use crate::client::models::MediaType;
use std::collections::HashSet;
use time::Duration;

fn entry(media_id: i64, age_minutes: i64) -> WatchHistoryEntry {
    WatchHistoryEntry {
        media_id,
        title: media_id.to_string(),
        orig_title: None,
        url: format!("https://hdrzk.org/films/{media_id}-test.html"),
        poster_url: None,
        media_type: MediaType::Movie,
        season: None,
        episode: None,
        episode_title: None,
        translator_id: None,
        translator_name: None,
        position_secs: 10.0,
        duration_secs: 100.0,
        updated_at: now_utc() - Duration::minutes(age_minutes),
    }
}

#[test]
fn reconciling_drops_entries_the_account_no_longer_lists() {
    let user_id = "storage-sync-test-account";
    let mut history = WatchHistory {
        entries: vec![entry(1, 10), entry(2, 10)],
    };

    history
        .retain_media_since(user_id, &HashSet::from([2]), now_utc())
        .unwrap();

    assert_eq!(history.entries.len(), 1);
    assert_eq!(history.entries[0].media_id, 2);
    let _ = std::fs::remove_file(WatchHistory::file_path(user_id));
}

/// A watch the provider has not published yet is not a deletion.
#[test]
fn reconciling_keeps_entries_written_since_the_cutoff() {
    let user_id = "storage-propagation-test-account";
    let mut history = WatchHistory {
        entries: vec![entry(3, 0)],
    };

    history
        .retain_media_since(user_id, &HashSet::new(), now_utc() - Duration::minutes(5))
        .unwrap();

    assert_eq!(history.entries.len(), 1);
    let _ = std::fs::remove_file(WatchHistory::file_path(user_id));
}

#[test]
fn existing_rfc3339_timestamps_round_trip() {
    let json = r#"{
            "media_id": 7,
            "title": "Test",
            "orig_title": null,
            "url": "https://hdrzk.org/films/7-test.html",
            "poster_url": null,
            "media_type": "Movie",
            "season": null,
            "episode": null,
            "episode_title": null,
            "translator_id": null,
            "translator_name": null,
            "position_secs": 42.0,
            "duration_secs": 120.0,
            "updated_at": "2026-11-04T15:38:02.123456789Z"
        }"#;
    let parsed: WatchHistoryEntry = serde_json::from_str(json).unwrap();
    let encoded = serde_json::to_string(&parsed).unwrap();
    let reparsed: WatchHistoryEntry = serde_json::from_str(&encoded).unwrap();
    assert_eq!(reparsed.updated_at, parsed.updated_at);
}

#[test]
fn a_finished_title_starts_over_and_the_latest_episode_wins() {
    let mut finished = entry(5, 0);
    finished.position_secs = 95.0;
    assert!(finished.is_finished());
    assert_eq!(finished.resume_secs(), 0.0);
    let midway = entry(5, 1);
    assert!(!midway.is_finished());
    assert_eq!(midway.resume_secs(), 10.0);

    let mut older = entry(5, 30);
    older.episode = Some(1);
    let history = WatchHistory {
        entries: vec![older, finished, midway],
    };
    assert_eq!(history.latest_for(5).unwrap().position_secs, 95.0);
    assert!(history.latest_for(6).is_none());
}

#[test]
fn a_rewatched_episode_replaces_its_earlier_entry() {
    let user_id = "storage-update-test-account";
    let mut history = WatchHistory::default();

    history.update_entry(user_id, entry(981, 0)).unwrap();
    history.update_entry(user_id, entry(981, 0)).unwrap();

    assert_eq!(history.entries.len(), 1);
    assert!(history.get_entry(981, None, None).is_some());
    let _ = std::fs::remove_file(WatchHistory::file_path(user_id));
}
