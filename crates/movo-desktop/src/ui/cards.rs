use crate::ui::localized_category_tag;
use crate::views::{PagedItems, restore_scroll};
use meridian_toolkit::{
    paint,
    prelude::*,
    style::{DIM, control_radius},
};
use movo_core::client::models::MediaItem;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const CARD_WIDTH: f32 = 164.0;
pub const POSTER_HEIGHT: f32 = 240.0;
pub const CARD_HEIGHT: f32 = 324.0;
pub const NARROW_CARD_HEIGHT: f32 = 304.0;
pub const GRID_GAP_X: f32 = 16.0;
pub const GRID_GAP_Y: f32 = 20.0;

const CARD_PADDING: f32 = 6.0;
const GRID_MAX_COLUMNS: usize = 8;
const GRID_MAX_WIDTH: f32 = GRID_MAX_COLUMNS as f32 * (CARD_WIDTH + 2.0 * CARD_PADDING)
    + (GRID_MAX_COLUMNS - 1) as f32 * GRID_GAP_X;
pub const GRID_HEADER_MAX_WIDTH: f32 = GRID_MAX_WIDTH - 2.0 * CARD_PADDING;

const NARROW_CARD_WIDTH: f32 = 150.0;
const NARROW_POSTER_HEIGHT: f32 = 220.0;
const NARROW_GRID_GAP_X: f32 = 8.0;
const NARROW_GRID_GAP_Y: f32 = 14.0;
const NARROW_GRID_MARGIN_X: f32 = 10.0;

#[derive(Debug, Clone, Copy)]
struct CardMetrics {
    poster_width: f32,
    poster_height: f32,
    card_height: f32,
    gap_x: f32,
    gap_y: f32,
    margin_x: f32,
}

impl CardMetrics {
    const fn for_layout(narrow: bool) -> Self {
        if narrow {
            Self {
                poster_width: NARROW_CARD_WIDTH,
                poster_height: NARROW_POSTER_HEIGHT,
                card_height: NARROW_CARD_HEIGHT,
                gap_x: NARROW_GRID_GAP_X,
                gap_y: NARROW_GRID_GAP_Y,
                margin_x: NARROW_GRID_MARGIN_X,
            }
        } else {
            Self {
                poster_width: CARD_WIDTH,
                poster_height: POSTER_HEIGHT,
                card_height: CARD_HEIGHT,
                gap_x: GRID_GAP_X,
                gap_y: GRID_GAP_Y,
                margin_x: crate::ui::PAGE_MARGIN - CARD_PADDING,
            }
        }
    }

    const fn card_outer_width(self) -> f32 {
        self.poster_width + 2.0 * CARD_PADDING
    }
}

/// Pre-formatted card metadata built once when items arrive so view rebuilds
/// avoid cloning `MediaItem` fields or formatting rating floats every frame.
#[derive(Debug, Clone)]
pub struct CardEntry {
    pub item: Arc<MediaItem>,
    pub subtitle: String,
    pub rating: Option<String>,
}

impl CardEntry {
    pub fn new(item: MediaItem) -> Self {
        let subtitle = card_subtitle(&item);
        let rating = item
            .rating
            .filter(|score| *score > 0.0)
            .map(|score| format!("{score:.1}"));
        Self {
            item: Arc::new(item),
            subtitle,
            rating,
        }
    }
}

pub fn poster_card<M: Clone + 'static>(
    entry: &CardEntry,
    poster_path: Option<&Path>,
    on_open: M,
) -> View<M> {
    poster_card_sized(entry, poster_path, on_open, CardMetrics::for_layout(false))
}

fn poster_card_sized<M: Clone + 'static>(
    entry: &CardEntry,
    poster_path: Option<&Path>,
    on_open: M,
    metrics: CardMetrics,
) -> View<M> {
    let poster = poster_box_text(
        poster_path,
        metrics.poster_width,
        metrics.poster_height,
        entry.rating.as_deref(),
        true,
    );
    let title = label(entry.item.title.clone())
        .font(Font::BODY.bold())
        .wrap_words()
        .max_lines(2)
        .align(Align::Start, Align::Start)
        .expand_width();
    let subtitle = (!entry.subtitle.is_empty()).then(|| {
        label(entry.subtitle.clone())
            .font(Font::SMALL)
            .ellipsize()
            .opacity(DIM)
            .align(Align::Start, Align::Start)
            .expand_width()
    });

    let card_outer_width = metrics.card_outer_width();
    col![poster, title, ..subtitle]
        .spacing(6.0)
        .padding(Insets::all(CARD_PADDING))
        .min_size(card_outer_width, metrics.card_height)
        .max_width(card_outer_width)
        .radius(14.0)
        .hover_background(paint::LIST_ROW_HOVER)
        .pressed_background(paint::LIST_ROW_PRESSED)
        .color_transition(Spring::QUICK)
        .press_scale()
        .on_press(on_open)
        .role(Role::Button)
        .accessible_name(entry.item.title.clone())
        .when(!entry.subtitle.is_empty(), |card| {
            card.accessible_description(entry.subtitle.clone())
        })
        .into()
}

pub fn poster_box<M: 'static>(
    poster_path: Option<&Path>,
    width: f32,
    height: f32,
    rating: Option<f32>,
) -> View<M> {
    let rating_text = rating
        .filter(|score| *score > 0.0)
        .map(|score| format!("{score:.1}"));
    poster_box_text(poster_path, width, height, rating_text.as_deref(), false)
}

fn poster_box_text<M: 'static>(
    poster_path: Option<&Path>,
    width: f32,
    height: f32,
    rating: Option<&str>,
    inside_card: bool,
) -> View<M> {
    // Rounding the image directly avoids a clipped group layer per poster,
    // which otherwise allocates an offscreen GPU tile texture for every card.
    let art: View<M> = match poster_path {
        Some(path) => {
            let pic = picture(path)
                .min_size(width, height)
                .max_width(width)
                .max_height(height);
            if inside_card {
                pic.radius_within(14.0, 6.0)
            } else {
                pic.radius(10.0)
            }
        }
        None => overlay![
            icon("video-x-generic-symbolic", (width * 0.25).clamp(18.0, 32.0))
                .color(Paint::Foreground(0.38))
                .align(Align::Center, Align::Center)
        ]
        .min_size(width, height)
        .max_width(width)
        .max_height(height)
        .into(),
    };
    let rating_pill = rating.map(|score| {
        overlay![
            label(score)
                .font(Font::SMALL.bold().tabular())
                .color(Paint::Color([1.0, 1.0, 1.0, 0.96]))
                .margin(Insets::xy(7.0, 2.0))
        ]
        .min_size(0.0, 20.0)
        .radius(control_radius(20.0))
        .background(Paint::Color([0.05, 0.07, 0.08, 0.78]))
        .align(Align::End, Align::Start)
        .margin(Insets::all(8.0))
    });

    let frame = overlay![art, ..rating_pill]
        .min_size(width, height)
        .max_width(width)
        .max_height(height)
        .background(paint::CARD)
        .border(1.0, paint::CARD_RIM);
    if inside_card {
        frame.radius_within(14.0, 6.0).into()
    } else {
        frame.radius(10.0).into()
    }
}

pub fn poster_rail<M: Clone + 'static>(
    cards: &[CardEntry],
    poster_paths: &HashMap<String, PathBuf>,
    narrow: bool,
    scroll_key: impl std::hash::Hash,
    on_open: impl Fn(Arc<MediaItem>) -> M,
) -> View<M> {
    let metrics = CardMetrics::for_layout(narrow);
    let views = cards.iter().enumerate().map(|(idx, entry)| {
        let path = entry
            .item
            .poster_url
            .as_deref()
            .and_then(|url| poster_paths.get(url))
            .map(Path::new);
        poster_card_sized(entry, path, on_open(Arc::clone(&entry.item)), metrics)
            .key((idx, entry.item.url.clone()))
    });
    let spacing = if narrow { 6.0 } else { 10.0 };
    scroll(
        Axis::Across,
        row(views)
            .spacing(spacing)
            .align(Align::Start, Align::Start)
            .padding(Insets::xy(metrics.margin_x, 4.0)),
    )
    .min_size(0.0, metrics.card_height + 12.0)
    .key(scroll_key)
    .into()
}

#[expect(
    clippy::too_many_arguments,
    reason = "poster grid accepts layout insets, restore generation, and open/scroll callbacks"
)]
pub fn poster_grid<M: Clone + 'static>(
    paged: &PagedItems,
    poster_paths: &Arc<HashMap<String, PathBuf>>,
    narrow: bool,
    top_inset: f32,
    bottom_inset: f32,
    scroll_restore_gen: u64,
    on_open: impl Fn(Arc<MediaItem>) -> M + 'static,
    on_scroll: impl Fn(ScrollBounds) -> M + 'static,
) -> View<M> {
    poster_grid_scroll(
        paged,
        poster_paths,
        narrow,
        top_inset,
        bottom_inset,
        scroll_restore_gen,
        on_open,
        on_scroll,
    )
    .expand()
    .key("poster-grid-scroll")
    .into()
}

#[expect(
    clippy::too_many_arguments,
    reason = "poster grid accepts layout insets, restore generation, and open/scroll callbacks"
)]
pub fn poster_grid_scroll<M: Clone + 'static>(
    paged: &PagedItems,
    poster_paths: &Arc<HashMap<String, PathBuf>>,
    narrow: bool,
    top_inset: f32,
    bottom_inset: f32,
    scroll_restore_gen: u64,
    on_open: impl Fn(Arc<MediaItem>) -> M + 'static,
    on_scroll: impl Fn(ScrollBounds) -> M + 'static,
) -> Scroll<M> {
    let cards = Arc::clone(&paged.cards);
    let poster_paths = Arc::clone(poster_paths);
    let count = cards.len();
    let metrics = CardMetrics::for_layout(narrow);
    let grid = lazy_grid(
        4,
        count,
        (metrics.card_outer_width(), metrics.card_height),
        move |index| {
            let entry = &cards[index];
            let path = entry
                .item
                .poster_url
                .as_deref()
                .and_then(|url| poster_paths.get(url))
                .map(Path::new);
            poster_card_sized(entry, path, on_open(Arc::clone(&entry.item)), metrics)
                .align(Align::Center, Align::Start)
                .key((index, entry.item.url.clone()))
        },
    )
    .fit_columns(2, GRID_MAX_COLUMNS)
    .grid_spacing(metrics.gap_x, metrics.gap_y)
    .clamp(GRID_MAX_WIDTH, GRID_MAX_WIDTH)
    .margin(Insets {
        top: 12.0,
        right: metrics.margin_x,
        bottom: 12.0,
        left: metrics.margin_x,
    });

    let footer = paged.loading_more.then(|| {
        row![spinner().min_size(20.0, 20.0)]
            .align(Align::Center, Align::Center)
            .margin(Insets::y(16.0))
    });

    let mut scroller = scroll(Axis::Down, col![grid, ..footer]);
    if top_inset > 0.0 || bottom_inset > 0.0 {
        scroller = scroller.scroll_insets(top_inset, bottom_inset);
    }
    restore_scroll(
        scroller.on_scrolled_bounds(on_scroll),
        paged.scroll_offset,
        scroll_restore_gen,
    )
}

fn card_subtitle(item: &MediaItem) -> String {
    if let Some(info) = item.info.as_deref().filter(|text| !text.trim().is_empty()) {
        return info.trim().to_owned();
    }
    let mut parts = Vec::new();
    if let Some(cat) = item.category.as_deref() {
        let label = localized_category_tag(cat).unwrap_or_else(|| cat.to_owned());
        if !label.is_empty() {
            parts.push(label);
        }
    }
    if let Some(year) = item.year {
        parts.push(year.to_string());
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests;
