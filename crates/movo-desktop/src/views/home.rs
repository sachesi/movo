use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::{CARD_HEIGHT, CardEntry, NARROW_CARD_HEIGHT, poster_rail};
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
use crate::ui::states::{error_view, loading_view};
use crate::ui::{PAGE_MARGIN, home_section_path, home_section_title};
use crate::views::LoadState;
use meridian_toolkit::prelude::*;
use movo_core::client::models::{HomeSection, MediaItem, ServerHistoryEntry};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Preview cards kept per Home rail; every rail offers View All for the full
/// paginated listing.
pub const HOME_RAIL_LIMIT: usize = 20;
const RAIL_HEADER_CHROME: f32 = 54.0;
const RAIL_SPACING_WIDE: f32 = 24.0;
const RAIL_SPACING_NARROW: f32 = 16.0;
const RAIL_STRIDE_Y: f32 = CARD_HEIGHT + RAIL_HEADER_CHROME + RAIL_SPACING_WIDE;

#[derive(Debug, Clone)]
pub struct HomeRail {
    pub id: String,
    pub cards: Vec<CardEntry>,
}

#[derive(Debug, Clone)]
struct HomeRailView {
    id: String,
    is_continue: bool,
    cards: Vec<CardEntry>,
}

#[derive(Debug, Default)]
pub struct HomeState {
    pub request_id: u64,
    pub sections: LoadState<Vec<HomeRail>>,
    pub continue_watching: Vec<CardEntry>,
    rails: Arc<Vec<HomeRailView>>,
    pub scroll_offset: f32,
    pub scroll_viewport: f32,
}

impl HomeState {
    pub fn is_unloaded(&self) -> bool {
        matches!(self.sections, LoadState::Idle)
    }

    pub fn set_idle(&mut self) {
        self.sections = LoadState::Idle;
        self.rebuild_rails();
    }

    pub fn begin_load(&mut self) -> u64 {
        self.request_id = self.request_id.wrapping_add(1);
        self.sections = LoadState::Loading;
        self.request_id
    }

    pub fn set_error(&mut self, error: String) {
        self.sections = LoadState::Error(error);
        self.rebuild_rails();
    }

    pub fn set_sections(&mut self, sections: Vec<HomeSection>) {
        let rails = sections
            .into_iter()
            .filter(|sec| !sec.items.is_empty())
            .map(|sec| HomeRail {
                id: sec.id,
                cards: sec
                    .items
                    .into_iter()
                    .take(HOME_RAIL_LIMIT)
                    .map(CardEntry::new)
                    .collect(),
            })
            .collect();
        self.sections = LoadState::Ready(rails);
        self.rebuild_rails();
    }

    pub fn set_continue_watching(&mut self, cards: Vec<CardEntry>) {
        self.continue_watching = cards;
        self.rebuild_rails();
    }

    fn rebuild_rails(&mut self) {
        let mut combined = Vec::new();
        if !self.continue_watching.is_empty() {
            combined.push(HomeRailView {
                id: "continue-watching".to_owned(),
                is_continue: true,
                cards: self.continue_watching.clone(),
            });
        }
        if let LoadState::Ready(rails) = &self.sections {
            combined.extend(rails.iter().map(|rail| HomeRailView {
                id: rail.id.clone(),
                is_continue: false,
                cards: rail.cards.clone(),
            }));
        }
        self.rails = Arc::new(combined);
    }

    /// Returns whether rail `index` sits within the visible vertical band (plus
    /// a one-rail prefetch margin) so off-screen rails do not fetch posters
    /// until scrolled near.
    pub fn rail_in_view(&self, index: usize) -> bool {
        let viewport = if self.scroll_viewport > 1.0 {
            self.scroll_viewport
        } else {
            900.0
        };
        let top = index as f32 * RAIL_STRIDE_Y;
        let bottom = top + RAIL_STRIDE_Y;
        let band_top = (self.scroll_offset - RAIL_STRIDE_Y).max(0.0);
        let band_bottom = self.scroll_offset + viewport + RAIL_STRIDE_Y;
        bottom >= band_top && top <= band_bottom
    }

    fn rail_count(&self) -> usize {
        self.rails.len()
    }

    fn visible_rail_span(&self) -> (usize, usize) {
        let count = self.rail_count();
        let mut first = count;
        let mut last = 0;
        for index in 0..count {
            if self.rail_in_view(index) {
                first = first.min(index);
                last = index + 1;
            }
        }
        (first, last)
    }

    pub fn update_scroll(&mut self, bounds: ScrollBounds) -> bool {
        self.update_scroll_metrics(bounds.offset, bounds.viewport)
    }

    fn update_scroll_metrics(&mut self, offset: f32, viewport: f32) -> bool {
        let before = self.visible_rail_span();
        self.scroll_offset = offset;
        self.scroll_viewport = viewport;
        self.visible_rail_span() != before
    }

    pub fn visible_poster_urls(&self) -> Vec<&str> {
        let mut urls = Vec::new();
        for (rail_index, rail) in self.rails.iter().enumerate() {
            if self.rail_in_view(rail_index) {
                urls.extend(
                    rail.cards
                        .iter()
                        .filter_map(|card| card.item.poster_url.as_deref()),
                );
            }
        }
        urls
    }
}

pub fn history_to_continue_cards(entries: &[ServerHistoryEntry]) -> Vec<CardEntry> {
    entries
        .iter()
        .filter(|entry| !entry.is_watched)
        .take(12)
        .map(|entry| {
            let info = match (&entry.info, &entry.additional_info) {
                (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => Some(format!("{a} · {b}")),
                (Some(a), _) if !a.is_empty() => Some(a.clone()),
                (_, Some(b)) if !b.is_empty() => Some(b.clone()),
                _ => entry.date.clone(),
            };
            CardEntry::new(MediaItem {
                id: entry.media_id().unwrap_or(0),
                title: entry.title.clone(),
                orig_title: None,
                url: entry.url.clone(),
                poster_url: entry.poster_url.clone(),
                year: None,
                category: None,
                rating: None,
                info,
            })
        })
        .collect()
}

pub fn page(
    state: &HomeState,
    posters: &PosterStore,
    narrow: bool,
    bottom_bar: bool,
) -> Page<Message> {
    let title = tr!("nav-home");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);
    match &state.sections {
        LoadState::Idle | LoadState::Loading => Page::new(loading_view(tr!("home-loading")))
            .title(title)
            .pinned(empty())
            .action(refresh),
        LoadState::Error(message) => Page::new(error_view(
            tr!("home-failed"),
            message,
            Message::RefreshActive,
        ))
        .title(title)
        .pinned(empty())
        .action(refresh),
        LoadState::Ready(_) => {
            if state.rails.is_empty() {
                Page::new(empty_state("user-home-symbolic", tr!("home-empty")))
                    .title(title)
                    .pinned(empty())
                    .action(refresh)
            } else {
                let rails = Arc::clone(&state.rails);
                let poster_paths = Arc::clone(posters.ready_paths());
                let (rail_height, spacing) = if narrow {
                    (NARROW_CARD_HEIGHT + RAIL_HEADER_CHROME, RAIL_SPACING_NARROW)
                } else {
                    (CARD_HEIGHT + RAIL_HEADER_CHROME, RAIL_SPACING_WIDE)
                };
                let bottom_pad = if bottom_bar {
                    16.0 + NARROW_BAR_CLEARANCE
                } else {
                    16.0
                };
                let list = lazy_grid(1, rails.len(), (1.0, rail_height), move |index| {
                    rail_section(&rails[index], &poster_paths, narrow)
                })
                .fit_columns(1, 1)
                .grid_spacing(0.0, spacing)
                .margin(Insets {
                    top: 12.0,
                    bottom: bottom_pad,
                    ..Insets::default()
                });
                let scrolled = scroll(Axis::Down, list)
                    .on_scrolled_bounds(Message::HomePageScroll)
                    .expand()
                    .key("home-scroll");
                Page::new(scrolled)
                    .title(title)
                    .pinned(empty())
                    .action(refresh)
            }
        }
    }
}

fn rail_section(
    rail: &HomeRailView,
    poster_paths: &HashMap<String, PathBuf>,
    narrow: bool,
) -> View<Message> {
    let heading = if rail.is_continue {
        tr!("home-continue-watching")
    } else {
        home_section_title(&rail.id)
    };
    let view_all = (!rail.is_continue)
        .then(|| home_section_path(&rail.id).map(|_| Message::OpenHomeSection(rail.id.clone())))
        .flatten();
    let trailing = view_all.map(|msg| button(tr!("view-all")).flat().on_press(msg));
    let header_margin = if narrow { 16.0 } else { PAGE_MARGIN };
    let header = row![
        label(heading)
            .font(Font::TITLE)
            .ellipsize()
            .align(Align::Start, Align::Center)
            .expand_width(),
        ..trailing,
    ]
    .spacing(12.0)
    .min_size(0.0, 34.0)
    .margin(Insets::x(header_margin));

    let strip = poster_rail(
        &rail.cards,
        poster_paths,
        narrow,
        ("rail-scroll", rail.id.clone()),
        Message::OpenMedia,
    );
    col![header, strip]
        .spacing(8.0)
        .key(("rail", rail.id.clone()))
        .into()
}

#[cfg(test)]
mod tests {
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
}
