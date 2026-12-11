use crate::ui::localized_category_tag;
use meridian_toolkit::{Scroll, ScrollDelta, Sender, paint, prelude::*, style::DIM};
use movo_core::client::models::MediaItem;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const CARD_WIDTH: f32 = 164.0;
pub const POSTER_HEIGHT: f32 = 240.0;
pub const CARD_HEIGHT: f32 = 324.0;
pub const GRID_GAP_X: f32 = 16.0;
pub const GRID_GAP_Y: f32 = 20.0;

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

#[derive(Debug, Clone, Default)]
pub struct ScrollTrack {
    pub offset: f32,
    pub viewport: f32,
    pub max_offset: f32,
    pub target: f32,
    pub generation: u64,
    pub smooth: bool,
}

impl ScrollTrack {
    pub fn sync(&mut self, bounds: ScrollBounds) {
        self.sync_metrics(bounds.offset, bounds.viewport, bounds.max_offset);
    }

    fn sync_metrics(&mut self, offset: f32, viewport: f32, max_offset: f32) {
        self.offset = offset;
        self.viewport = viewport;
        self.max_offset = max_offset;
        self.target = offset;
    }

    pub fn advance(&mut self, delta: f32, notches: bool) {
        let step = if notches {
            let shown = self.viewport.max(1.0);
            delta * shown.powf(2.0 / 3.0)
        } else {
            delta
        };
        let next = (self.target + step).clamp(0.0, self.max_offset);
        if (next - self.target).abs() < 0.01 && (next - self.offset).abs() < 0.01 {
            return;
        }
        self.target = next;
        self.smooth = notches;
        self.generation = self.generation.wrapping_add(1);
    }

    pub fn apply<M>(&self, scroll: Scroll<M>) -> Scroll<M> {
        if self.generation == 0 {
            return scroll;
        }
        if self.smooth {
            scroll.scroll_to(self.target, self.generation)
        } else {
            scroll.jump_to(self.target, self.generation)
        }
    }
}

pub fn is_horizontal_scroll(delta: &ScrollDelta) -> bool {
    is_horizontal_scroll_values(delta.dx, delta.dy, delta.keys.shift)
}

fn is_horizontal_scroll_values(dx: f32, dy: f32, shift: bool) -> bool {
    shift || dx.abs() > dy.abs()
}

pub fn poster_card<M: Clone + 'static>(
    entry: &CardEntry,
    poster_path: Option<&Path>,
    on_open: M,
) -> View<M> {
    let poster = poster_box_text(
        poster_path,
        CARD_WIDTH,
        POSTER_HEIGHT,
        entry.rating.as_deref(),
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

    let card_outer_width = CARD_WIDTH + 12.0;
    col![poster, title, ..subtitle]
        .spacing(6.0)
        .padding(Insets::all(6.0))
        .min_size(card_outer_width, CARD_HEIGHT)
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
    poster_box_text(poster_path, width, height, rating_text.as_deref())
}

fn poster_box_text<M: 'static>(
    poster_path: Option<&Path>,
    width: f32,
    height: f32,
    rating: Option<&str>,
) -> View<M> {
    // Rounding the image directly avoids a clipped group layer per poster,
    // which otherwise allocates an offscreen GPU tile texture for every card.
    let art: View<M> = match poster_path {
        Some(path) => picture(path)
            .radius(10.0)
            .min_size(width, height)
            .max_width(width)
            .max_height(height),
        None => overlay![
            icon("video-x-generic-symbolic", (width * 0.25).clamp(18.0, 32.0))
                .opacity(0.38)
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
        .radius(7.0)
        .background(Paint::Color([0.05, 0.07, 0.08, 0.78]))
        .align(Align::End, Align::Start)
        .margin(Insets::all(8.0))
    });

    overlay![art, ..rating_pill]
        .min_size(width, height)
        .max_width(width)
        .max_height(height)
        .radius(10.0)
        .background(paint::CARD)
        .border(1.0, paint::CARD_RIM)
        .into()
}

pub fn poster_rail<M: Clone + 'static>(
    cards: &[CardEntry],
    poster_paths: &HashMap<String, PathBuf>,
    mount_posters: bool,
    sender: Sender<M>,
    on_open: impl Fn(Arc<MediaItem>) -> M,
    on_vertical_wheel: impl Fn(ScrollDelta) -> M + 'static,
) -> View<M> {
    let views = cards.iter().enumerate().map(|(idx, entry)| {
        let path = mount_posters
            .then(|| {
                entry
                    .item
                    .poster_url
                    .as_deref()
                    .and_then(|url| poster_paths.get(url))
                    .map(Path::new)
            })
            .flatten();
        poster_card(entry, path, on_open(Arc::clone(&entry.item)))
            .key((idx, entry.item.url.clone()))
    });
    scroll(
        Axis::Across,
        row(views)
            .spacing(10.0)
            .align(Align::Start, Align::Start)
            .padding(Insets::xy(crate::ui::PAGE_MARGIN - 6.0, 4.0)),
    )
    .on_scroll_direct(move |delta| {
        // Horizontal input falls through to native toolkit scrolling (zero rebuilds);
        // vertical input is redirected to the enclosing page scroll track.
        if is_horizontal_scroll(&delta) {
            return false;
        }
        if delta.dy != 0.0 {
            sender.send(on_vertical_wheel(delta));
        }
        true
    })
    .min_size(0.0, CARD_HEIGHT + 12.0)
    .into()
}

pub fn poster_grid<M: Clone + 'static>(
    cards: &Arc<[CardEntry]>,
    poster_paths: &Arc<HashMap<String, PathBuf>>,
    loading_more: bool,
    can_load_more: bool,
    bottom_clearance: f32,
    on_open: impl Fn(Arc<MediaItem>) -> M + 'static,
    on_scroll: impl Fn(ScrollBounds) -> M + 'static,
) -> View<M> {
    let cards = Arc::clone(cards);
    let poster_paths = Arc::clone(poster_paths);
    let count = cards.len();
    let grid = lazy_grid(4, count, (CARD_WIDTH + 12.0, CARD_HEIGHT), move |index| {
        let entry = &cards[index];
        let path = entry
            .item
            .poster_url
            .as_deref()
            .and_then(|url| poster_paths.get(url))
            .map(Path::new);
        poster_card(entry, path, on_open(Arc::clone(&entry.item)))
            .key((index, entry.item.url.clone()))
    })
    .fit_columns(2, 8)
    .keep_cell_width()
    .grid_spacing(GRID_GAP_X, GRID_GAP_Y)
    .margin(Insets {
        top: 12.0,
        right: crate::ui::PAGE_MARGIN - 6.0,
        bottom: 12.0 + bottom_clearance,
        left: crate::ui::PAGE_MARGIN - 6.0,
    });

    let footer = loading_more.then(|| {
        row![spinner().min_size(20.0, 20.0)]
            .align(Align::Center, Align::Center)
            .margin(Insets::y(16.0))
    });

    let scroller = scroll(Axis::Down, col![grid, ..footer]);
    let scroller = if can_load_more {
        scroller.on_scrolled_bounds(on_scroll)
    } else {
        scroller
    };
    scroller.expand().into()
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
mod tests {
    use super::{ScrollTrack, is_horizontal_scroll_values};

    fn track(viewport: f32, max_offset: f32) -> ScrollTrack {
        let mut t = ScrollTrack::default();
        t.sync_metrics(0.0, viewport, max_offset);
        t
    }

    #[test]
    fn classifies_horizontal_vs_vertical_scroll_intent() {
        assert!(!is_horizontal_scroll_values(0.0, 1.0, false));
        assert!(!is_horizontal_scroll_values(2.0, 35.0, false));
        assert!(is_horizontal_scroll_values(0.0, 1.0, true));
        assert!(is_horizontal_scroll_values(40.0, 4.0, false));
    }

    #[test]
    fn scroll_track_advances_and_clamps() {
        let mut page = track(600.0, 1200.0);
        page.advance(1.0, true);
        assert!(page.target > 0.0 && page.generation == 1);
        page.advance(50_000.0, false);
        assert_eq!(page.target, 1200.0);
    }
}
