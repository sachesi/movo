use crate::posters::PosterStore;
use crate::ui::localized_category_tag;
use meridian_toolkit::{Scroll, ScrollDelta, paint, prelude::*, style::DIM};
use movo_core::client::models::MediaItem;
use std::path::Path;
use std::sync::Arc;

pub const CARD_WIDTH: f32 = 164.0;
pub const POSTER_HEIGHT: f32 = 240.0;
pub const CARD_HEIGHT: f32 = 324.0;
pub const GRID_GAP_X: f32 = 16.0;
pub const GRID_GAP_Y: f32 = 20.0;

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

/// Routes wheel and touchpad scroll events received over a horizontal rail:
/// horizontal input (`Shift` + wheel or horizontal dominant delta) scrolls the
/// rail, while vertical input scrolls the enclosing vertical page.
pub fn route_rail_wheel(page: &mut ScrollTrack, rail: &mut ScrollTrack, delta: &ScrollDelta) {
    route_rail_wheel_values(
        page,
        rail,
        delta.dx,
        delta.dy,
        delta.keys.shift,
        delta.notches,
    );
}

fn route_rail_wheel_values(
    page: &mut ScrollTrack,
    rail: &mut ScrollTrack,
    dx: f32,
    dy: f32,
    shift: bool,
    notches: bool,
) {
    let horizontal = shift || dx.abs() > dy.abs();
    if horizontal {
        let amount = if dx != 0.0 { dx } else { dy };
        rail.advance(amount, notches);
    } else if dy != 0.0 {
        page.advance(dy, notches);
    }
}

pub fn poster_card<M: Clone + 'static>(
    item: &MediaItem,
    poster_path: Option<&Path>,
    on_open: M,
) -> View<M> {
    let poster = poster_box(poster_path, CARD_WIDTH, POSTER_HEIGHT, item.rating);
    let title = label(item.title.clone())
        .font(Font::BODY.bold())
        .wrap_words()
        .max_lines(2)
        .align(Align::Start, Align::Start)
        .expand_width();
    let subtitle_text = card_subtitle(item);
    let subtitle = (!subtitle_text.is_empty()).then(|| {
        label(subtitle_text.clone())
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
        .accessible_name(item.title.clone())
        .when(!subtitle_text.is_empty(), |card| {
            card.accessible_description(subtitle_text)
        })
        .into()
}

pub fn poster_box<M: 'static>(
    poster_path: Option<&Path>,
    width: f32,
    height: f32,
    rating: Option<f32>,
) -> View<M> {
    let art: View<M> = match poster_path {
        Some(path) => picture(path)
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
    let rating_pill = rating.filter(|score| *score > 0.0).map(|score| {
        overlay![
            label(format!("{score:.1}"))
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
        .clip()
        .background(paint::CARD)
        .border(1.0, paint::CARD_RIM)
        .into()
}

pub fn poster_rail<M: Clone + 'static>(
    items: &[MediaItem],
    posters: &PosterStore,
    track: &ScrollTrack,
    on_open: impl Fn(Arc<MediaItem>) -> M,
    on_bounds: impl Fn(ScrollBounds) -> M + 'static,
    on_wheel: impl Fn(ScrollDelta) -> M + 'static,
) -> View<M> {
    let cards = items.iter().enumerate().map(|(idx, item)| {
        let path = item
            .poster_url
            .as_deref()
            .and_then(|url| posters.path(url))
            .map(Path::new);
        poster_card(item, path, on_open(Arc::new(item.clone()))).key((idx, item.url.clone()))
    });
    track
        .apply(scroll(
            Axis::Across,
            row(cards)
                .spacing(10.0)
                .align(Align::Start, Align::Start)
                .padding(Insets::xy(crate::ui::PAGE_MARGIN - 6.0, 4.0)),
        ))
        .on_scrolled_bounds(on_bounds)
        .on_scroll(on_wheel)
        .min_size(0.0, CARD_HEIGHT + 12.0)
        .into()
}

pub fn poster_grid<M: Clone + 'static>(
    items: &[MediaItem],
    posters: &PosterStore,
    loading_more: bool,
    bottom_clearance: f32,
    on_open: impl Fn(Arc<MediaItem>) -> M + 'static,
    on_scroll: impl Fn(ScrollBounds) -> M + 'static,
) -> View<M> {
    let cards: Vec<(Arc<MediaItem>, Option<std::path::PathBuf>)> = items
        .iter()
        .map(|item| {
            let path = item
                .poster_url
                .as_deref()
                .and_then(|url| posters.path(url))
                .cloned();
            (Arc::new(item.clone()), path)
        })
        .collect();
    let count = cards.len();
    let grid = lazy_grid(4, count, (CARD_WIDTH + 12.0, CARD_HEIGHT), move |index| {
        let (item, path) = &cards[index];
        poster_card(item, path.as_deref(), on_open(Arc::clone(item))).key((index, item.url.clone()))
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

    scroll(Axis::Down, col![grid, ..footer])
        .on_scrolled_bounds(on_scroll)
        .expand()
        .into()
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
    use super::{ScrollTrack, route_rail_wheel_values};

    fn track(viewport: f32, max_offset: f32) -> ScrollTrack {
        let mut t = ScrollTrack::default();
        t.sync_metrics(0.0, viewport, max_offset);
        t
    }

    #[test]
    fn plain_wheel_over_rail_scrolls_page_vertically_only() {
        let mut page = track(600.0, 1200.0);
        let mut rail = track(900.0, 2000.0);

        route_rail_wheel_values(&mut page, &mut rail, 0.0, 1.0, false, true);

        assert!(page.target > 0.0 && page.generation == 1);
        assert_eq!(rail.target, 0.0);
        assert_eq!(rail.generation, 0);
    }

    #[test]
    fn shift_wheel_and_horizontal_swipe_scroll_rail_only() {
        let mut page = track(600.0, 1200.0);
        let mut rail = track(900.0, 2000.0);

        route_rail_wheel_values(&mut page, &mut rail, 0.0, 1.0, true, true);
        assert!(rail.target > 0.0 && rail.generation == 1);
        assert_eq!(page.target, 0.0);
        assert_eq!(page.generation, 0);

        let before = rail.target;
        route_rail_wheel_values(&mut page, &mut rail, 40.0, 4.0, false, false);
        assert!((rail.target - (before + 40.0)).abs() < 0.01);
        assert_eq!(page.target, 0.0);
    }

    #[test]
    fn vertical_touchpad_swipe_over_rail_scrolls_page_only() {
        let mut page = track(600.0, 1200.0);
        let mut rail = track(900.0, 2000.0);

        route_rail_wheel_values(&mut page, &mut rail, 2.0, 35.0, false, false);

        assert!((page.target - 35.0).abs() < 0.01);
        assert_eq!(rail.target, 0.0);
    }
}
