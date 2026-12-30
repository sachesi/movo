use super::{HISTORY_ROW_STRIDE_Y, HistoryState};
use crate::message::Message;
use crate::posters::PosterStore;
use meridian_toolkit::prelude::*;
use meridian_toolkit::style::{Choices, Scheme};
use meridian_toolkit::testing::AppDriver;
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

struct HistoryHost {
    state: HistoryState,
    posters: PosterStore,
    scheme: Scheme,
}

impl App for HistoryHost {
    type Message = Message;

    fn choices(&self, session: Choices) -> Choices {
        Choices {
            scheme: self.scheme,
            ..session
        }
    }

    fn update(&mut self, _message: Message) {}

    fn body(&self, cx: &Context) -> Body<Message> {
        let toolbar_h = meridian_toolkit::toolbar_height(cx.style().corner_scale);
        Body::page(super::page(
            &self.state,
            true,
            &self.posters,
            cx.narrow(),
            toolbar_h,
            cx.bottom_clearance(),
            0,
        ))
    }
}

fn luma(color: [f32; 4]) -> f32 {
    0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]
}

fn assert_opaque(color: [f32; 4], state: &str, scheme: Scheme) {
    assert!(
        (color[3] - 1.0).abs() < 1e-4,
        "{state} fill must stay opaque in {scheme:?}: {color:?}"
    );
}

fn assert_row_hover_and_press(scheme: Scheme) {
    let mut state = HistoryState::default();
    state.set_synced(&sample_synced(8));
    let mut app = AppDriver::with_size(1160.0, 760.0, move |_| HistoryHost {
        state,
        posters: PosterStore::default(),
        scheme,
    });

    let rest = app.drawn_background_of_key("h-0").expect("h-0 drawn");
    assert_opaque(rest.color, "rest", scheme);

    let cx = rest.rect.x + rest.rect.width / 2.0;
    let cy = rest.rect.y + rest.rect.height / 2.0;
    app.pointer_move(cx, cy);
    let hovered = app.drawn_background_of_key("h-0").expect("h-0 hovered");
    assert_opaque(hovered.color, "hovered", scheme);

    app.pointer_down(cx, cy);
    let pressed = app.drawn_background_of_key("h-0").expect("h-0 pressed");
    assert_opaque(pressed.color, "pressed", scheme);

    let (rest_l, hover_l, press_l) = (luma(rest.color), luma(hovered.color), luma(pressed.color));
    let dir = match scheme {
        Scheme::Dark => 1.0,
        Scheme::Light => -1.0,
    };
    assert!(
        (hover_l - rest_l) * dir > 0.0,
        "{scheme:?} hover should shift toward ink: {rest_l} -> {hover_l}"
    );
    assert!(
        (press_l - hover_l) * dir > 0.0,
        "{scheme:?} press should shift further toward ink: {hover_l} -> {press_l}"
    );

    app.pointer_up();
    app.pointer_leave();
    let after = app.drawn_background_of_key("h-0").expect("h-0 after leave");
    assert_eq!(after.color, rest.color);
}

#[test]
fn history_row_hover_and_press_stay_opaque_and_shift_toward_ink() {
    assert_row_hover_and_press(Scheme::Dark);
    assert_row_hover_and_press(Scheme::Light);
}
