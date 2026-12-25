use super::{HomeState, RAIL_STRIDE_Y};
use movo_core::client::models::{HomeSection, MediaItem};

fn sample_home(rail_count: usize) -> HomeState {
    let sections = (0..rail_count)
        .map(|idx| HomeSection {
            id: format!("rail-{idx}"),
            items: vec![MediaItem {
                id: idx as i64 + 1,
                title: format!("Title {idx}"),
                orig_title: None,
                url: format!("/films/{idx}.html"),
                poster_url: Some(format!("https://cdn.example/rail-{idx}.jpg")),
                year: None,
                category: None,
                rating: None,
                info: None,
            }],
        })
        .collect();
    let mut home = HomeState::default();
    home.set_sections(sections);
    home
}

#[test]
fn update_scroll_reports_change_only_when_visible_rail_band_shifts() {
    let mut home = sample_home(6);
    assert!(!home.update_scroll_metrics(0.0, 900.0));
    assert!(!home.update_scroll_metrics(24.0, 900.0));
    assert!(home.update_scroll_metrics(RAIL_STRIDE_Y * 2.0 + 12.0, 900.0));
    assert!(!home.update_scroll_metrics(RAIL_STRIDE_Y * 2.0 + 24.0, 900.0));
}
