use super::{CARD_WIDTH, CardEntry, CardMetrics, POSTER_HEIGHT, poster_grid};
use crate::message::Message;
use crate::posters::PosterStore;
use crate::views::PagedItems;
use crate::views::catalog::{self, CatalogState};
use meridian_toolkit::prelude::*;
use meridian_toolkit::testing::AppDriver;
use movo_core::client::models::MediaItem;

fn sample_paged(count: usize) -> PagedItems {
    let items: Vec<MediaItem> = (0..count)
        .map(|idx| MediaItem {
            id: idx as i64,
            title: format!("Title {idx}"),
            orig_title: None,
            url: format!("/films/{idx}-title.html"),
            poster_url: None,
            year: Some(2026),
            category: Some("films".to_owned()),
            rating: None,
            info: None,
        })
        .collect();
    let cards: Vec<CardEntry> = items.iter().cloned().map(CardEntry::new).collect();
    let mut paged = PagedItems::default();
    paged.items = items;
    paged.cards = std::sync::Arc::from(cards);
    paged.loaded_once = true;
    paged
}

struct GridHost {
    paged: PagedItems,
    posters: PosterStore,
}

impl App for GridHost {
    type Message = Message;

    fn update(&mut self, _message: Message) {}

    fn body(&self, cx: &Context) -> Body<Message> {
        let grid = poster_grid(
            &self.paged,
            self.posters.ready_paths(),
            cx.narrow(),
            0.0,
            0.0,
            0,
            Message::OpenMedia,
            Message::CollectionsScroll,
        );
        Body::page(Page::new(grid).title("Grid"))
    }
}

struct CatalogHost {
    state: CatalogState,
    posters: PosterStore,
}

impl App for CatalogHost {
    type Message = Message;

    fn update(&mut self, _message: Message) {}

    fn body(&self, cx: &Context) -> Body<Message> {
        Body::page(catalog::page(&self.state, &self.posters, cx.narrow(), 0))
    }
}

fn first_row_posters(
    backgrounds: &[meridian_toolkit::canvas::Rectangle],
    width: f32,
    height: f32,
) -> Vec<meridian_toolkit::canvas::Rect> {
    let mut posters: Vec<_> = backgrounds
        .iter()
        .map(|bg| bg.rect)
        .filter(|r| (r.width - width).abs() < 1.0 && (r.height - height).abs() < 1.0)
        .collect();
    let top_y = posters.iter().map(|r| r.y).fold(f32::INFINITY, f32::min);
    posters.retain(|r| (r.y - top_y).abs() < 1.0);
    posters.sort_by(|a, b| a.x.total_cmp(&b.x));
    posters
}

fn assert_balanced_grid_row(
    window_w: f32,
    window_h: f32,
    count: usize,
    expected_cols: usize,
    poster_size: (f32, f32),
    tolerance: f32,
) {
    let app = AppDriver::with_size(window_w, window_h, |_| GridHost {
        paged: sample_paged(count),
        posters: PosterStore::default(),
    });
    let row = first_row_posters(&app.drawn_backgrounds(), poster_size.0, poster_size.1);
    assert_eq!(row.len(), expected_cols, "columns at {window_w} px");
    let left = row.first().expect("first poster").x;
    let last = row.last().expect("last poster");
    let right = window_w - (last.x + last.width);
    assert!(
        (left - right).abs() <= tolerance,
        "unbalanced gutters at {window_w} px: left={left}, right={right}"
    );
}

#[test]
fn narrow_two_column_grid_fits_minimum_window_width() {
    let narrow = CardMetrics::for_layout(true);
    let two_col_width = 2.0 * narrow.card_outer_width() + narrow.gap_x + 2.0 * narrow.margin_x;
    assert!(
        two_col_width <= 360.0,
        "narrow two-column poster grid ({two_col_width} px) overflows 360 px minimum width"
    );
}

#[test]
fn poster_grid_centers_eight_column_band_and_balances_widths() {
    let narrow = CardMetrics::for_layout(true);
    assert_balanced_grid_row(2560.0, 1000.0, 16, 8, (CARD_WIDTH, POSTER_HEIGHT), 2.0);
    assert_balanced_grid_row(1350.0, 900.0, 12, 6, (CARD_WIDTH, POSTER_HEIGHT), 4.0);
    assert_balanced_grid_row(
        360.0,
        700.0,
        6,
        2,
        (narrow.poster_width, narrow.poster_height),
        2.0,
    );
}

#[test]
fn catalog_filter_bar_aligns_with_centered_poster_grid_on_wide_windows() {
    let wide_w = 2560.0;
    let state = CatalogState {
        paged: sample_paged(16),
        ..CatalogState::default()
    };
    let app = AppDriver::with_size(wide_w, 1000.0, |_| CatalogHost {
        state,
        posters: PosterStore::default(),
    });
    let backgrounds = app.drawn_backgrounds();
    let row = first_row_posters(&backgrounds, CARD_WIDTH, POSTER_HEIGHT);
    assert_eq!(row.len(), 8);
    let first_poster = row[0];
    assert!(
        first_poster.x > 400.0,
        "wide catalog grid should be centered, got x={}",
        first_poster.x
    );
    let toolbar_h = meridian_toolkit::toolbar_height(1.0);
    let filter_x = backgrounds
        .iter()
        .map(|bg| bg.rect)
        .filter(|r| {
            r.y >= toolbar_h - 1.0
                && r.y + r.height <= first_poster.y
                && r.width >= 40.0
                && r.width < 400.0
                && r.height >= 24.0
        })
        .map(|r| r.x)
        .fold(f32::INFINITY, f32::min);
    assert!(
        (filter_x - first_poster.x).abs() <= 2.0,
        "catalog filter bar ({filter_x}) should align with first poster ({})",
        first_poster.x
    );
}
