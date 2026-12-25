use super::{HISTORY_ROW_STRIDE_Y, HistoryState};
use movo_core::client::SyncedHistory;
use movo_core::client::models::ServerHistoryEntry;
use movo_core::storage::history::WatchHistory;

fn sample_synced(count: usize) -> SyncedHistory {
    let entries = (0..count)
        .map(|idx| ServerHistoryEntry {
            id: format!("h-{idx}"),
            title: format!("Title {idx}"),
            url: format!("/films/{idx}-title.html"),
            poster_url: Some(format!("https://cdn.example/poster-{idx}.jpg")),
            info: Some(format!("Season 1, Episode {}", idx + 1)),
            additional_info: None,
            date: Some("2026-01-01".to_owned()),
            is_watched: idx % 5 == 0,
        })
        .collect();
    SyncedHistory {
        entries,
        local: WatchHistory::default(),
    }
}

#[test]
fn visible_poster_urls_stay_bounded_and_advance_with_scroll() {
    let mut state = HistoryState::default();
    state.set_synced(&sample_synced(200));

    let initial = state.visible_poster_urls();
    assert!(initial.len() < 30, "expected bounded initial poster window");
    assert_eq!(
        initial.first().copied(),
        Some("https://cdn.example/poster-0.jpg")
    );

    assert!(!state.update_scroll_metrics(8.0, 900.0));
    assert!(state.update_scroll_metrics(HISTORY_ROW_STRIDE_Y * 40.0, 900.0));
    let scrolled = state.visible_poster_urls();
    assert!(scrolled.contains(&"https://cdn.example/poster-40.jpg"));
    assert!(!scrolled.contains(&"https://cdn.example/poster-0.jpg"));
}

#[test]
fn watched_and_remove_updates_keep_continue_cards_in_sync() {
    let mut state = HistoryState::default();
    state.set_synced(&sample_synced(20));

    assert_eq!(state.continue_cards().len(), 12);
    assert!(state.set_watched("h-1", true));
    assert!(
        !state
            .continue_cards()
            .iter()
            .any(|c| c.item.title == "Title 1")
    );

    assert!(state.remove_entry("h-2"));
    assert!(
        !state
            .continue_cards()
            .iter()
            .any(|c| c.item.title == "Title 2")
    );
}
