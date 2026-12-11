use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::{CARD_HEIGHT, CardEntry, ScrollTrack, poster_rail};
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
    pub page_scroll: ScrollTrack,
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
        let viewport = if self.page_scroll.viewport > 1.0 {
            self.page_scroll.viewport
        } else {
            900.0
        };
        let top = index as f32 * RAIL_STRIDE_Y;
        let bottom = top + RAIL_STRIDE_Y;
        let band_top = (self.page_scroll.offset - RAIL_STRIDE_Y).max(0.0);
        let band_bottom = self.page_scroll.offset + viewport + RAIL_STRIDE_Y;
        bottom >= band_top && top <= band_bottom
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

pub fn page(
    state: &HomeState,
    posters: &PosterStore,
    sender: &Sender<Message>,
    narrow: bool,
) -> Page<Message> {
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
                    sender.clone(),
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
                    sender.clone(),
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
                let scrolled = state
                    .page_scroll
                    .apply(scroll(Axis::Down, body))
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
    sender: Sender<Message>,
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

    let strip = poster_rail(
        cards,
        poster_paths,
        mount_posters,
        sender,
        Message::OpenMedia,
        |delta| Message::HomePageWheel(Box::new(delta)),
    );
    col![header, strip].spacing(8.0).into()
}
