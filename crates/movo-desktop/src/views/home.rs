use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::{CARD_HEIGHT, CardEntry, poster_rail};
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
use crate::ui::states::{error_view, loading_view};
use crate::ui::{PAGE_MARGIN, home_section_path, home_section_title};
use crate::views::LoadState;
use meridian_toolkit::prelude::*;
use movo_core::client::models::{HomeSection, MediaItem, ServerHistoryEntry};

/// Preview cards kept per Home rail; every rail offers View All for the full
/// paginated listing.
pub const HOME_RAIL_LIMIT: usize = 20;
const RAIL_STRIDE_Y: f32 = CARD_HEIGHT + 72.0;

#[derive(Debug, Clone)]
pub struct HomeRail {
    pub id: String,
    pub cards: Vec<CardEntry>,
}

#[derive(Debug, Default)]
pub struct HomeState {
    pub sections: LoadState<Vec<HomeRail>>,
    pub continue_watching: Vec<CardEntry>,
    pub scroll_offset: f32,
    pub scroll_viewport: f32,
}

impl HomeState {
    pub fn is_unloaded(&self) -> bool {
        matches!(self.sections, LoadState::Idle)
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
    }

    /// Returns whether rail `index` sits within the visible vertical band (plus
    /// a one-rail prefetch margin) so off-screen rails do not decode posters or
    /// hold GPU textures until scrolled near.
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
        let continue_count = usize::from(!self.continue_watching.is_empty());
        let section_count = match &self.sections {
            LoadState::Ready(rails) => rails.len(),
            _ => 0,
        };
        continue_count + section_count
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
        let mut rail_index = 0usize;
        if !self.continue_watching.is_empty() {
            if self.rail_in_view(rail_index) {
                urls.extend(
                    self.continue_watching
                        .iter()
                        .filter_map(|card| card.item.poster_url.as_deref()),
                );
            }
            rail_index += 1;
        }
        if let LoadState::Ready(rails) = &self.sections {
            for rail in rails {
                if self.rail_in_view(rail_index) {
                    urls.extend(
                        rail.cards
                            .iter()
                            .filter_map(|card| card.item.poster_url.as_deref()),
                    );
                }
                rail_index += 1;
            }
        }
        urls
    }
}

pub fn history_to_continue_cards(entries: Vec<ServerHistoryEntry>) -> Vec<CardEntry> {
    entries
        .into_iter()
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
                title: entry.title,
                orig_title: None,
                url: entry.url,
                poster_url: entry.poster_url,
                year: None,
                category: None,
                rating: None,
                info,
            })
        })
        .collect()
}

pub fn page(state: &HomeState, posters: &PosterStore, narrow: bool) -> Page<Message> {
    let title = tr!("nav-home");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);
    match &state.sections {
        LoadState::Idle | LoadState::Loading => Page::new(loading_view(tr!("home-loading")))
            .title(title)
            .action(refresh),
        LoadState::Error(message) => Page::new(error_view(
            tr!("home-failed"),
            message,
            Message::RefreshActive,
        ))
        .title(title)
        .action(refresh),
        LoadState::Ready(rails) => {
            let paths = posters.ready_paths();
            let mut blocks: Vec<View<Message>> = Vec::new();
            let mut rail_index = 0usize;
            if !state.continue_watching.is_empty() {
                blocks.push(rail_section(
                    tr!("home-continue-watching"),
                    None,
                    &state.continue_watching,
                    paths,
                    state.rail_in_view(rail_index),
                ));
                rail_index += 1;
            }
            for rail in rails {
                let open_all =
                    home_section_path(&rail.id).map(|_| Message::OpenHomeSection(rail.id.clone()));
                blocks.push(rail_section(
                    home_section_title(&rail.id),
                    open_all,
                    &rail.cards,
                    paths,
                    state.rail_in_view(rail_index),
                ));
                rail_index += 1;
            }
            if blocks.is_empty() {
                Page::new(empty_state("user-home-symbolic", tr!("home-empty")))
                    .title(title)
                    .action(refresh)
            } else {
                let bottom_pad = if narrow {
                    16.0 + NARROW_BAR_CLEARANCE
                } else {
                    16.0
                };
                let body = column(blocks).spacing(24.0).margin(Insets {
                    top: 12.0,
                    bottom: bottom_pad,
                    ..Insets::default()
                });
                let scrolled = scroll(Axis::Down, body)
                    .on_scrolled_bounds(Message::HomePageScroll)
                    .expand();
                Page::new(scrolled).title(title).action(refresh)
            }
        }
    }
}

fn rail_section(
    heading: String,
    view_all: Option<Message>,
    cards: &[CardEntry],
    poster_paths: &std::collections::HashMap<String, std::path::PathBuf>,
    mount_posters: bool,
) -> View<Message> {
    let trailing = view_all.map(|msg| button(tr!("view-all")).flat().on_press(msg));
    let header = row![
        label(heading)
            .font(Font::TITLE)
            .align(Align::Start, Align::Center)
            .expand_width(),
        ..trailing,
    ]
    .spacing(12.0)
    .margin(Insets::x(PAGE_MARGIN));

    let strip = poster_rail(cards, poster_paths, mount_posters, Message::OpenMedia);
    col![header, strip].spacing(8.0).into()
}

#[cfg(test)]
mod tests {
    use super::{HomeRail, HomeState, RAIL_STRIDE_Y};
    use crate::views::LoadState;

    fn sample_home(rail_count: usize) -> HomeState {
        let rails = (0..rail_count)
            .map(|idx| HomeRail {
                id: format!("rail-{idx}"),
                cards: Vec::new(),
            })
            .collect();
        HomeState {
            sections: LoadState::Ready(rails),
            ..HomeState::default()
        }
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
