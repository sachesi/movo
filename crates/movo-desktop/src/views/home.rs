use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::{ScrollTrack, poster_rail};
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
use crate::ui::states::{error_view, loading_view};
use crate::ui::{PAGE_MARGIN, home_section_path, home_section_title};
use crate::views::LoadState;
use meridian_toolkit::prelude::*;
use movo_core::client::models::{HomeSection, MediaItem, ServerHistoryEntry};

#[derive(Debug, Default)]
pub struct HomeState {
    pub sections: LoadState<Vec<HomeSection>>,
    pub continue_watching: Vec<MediaItem>,
    pub page_scroll: ScrollTrack,
    pub rail_scrolls: Vec<ScrollTrack>,
}

impl HomeState {
    pub fn is_unloaded(&self) -> bool {
        matches!(self.sections, LoadState::Idle)
    }

    pub fn rail_track(&self, index: usize) -> ScrollTrack {
        self.rail_scrolls.get(index).cloned().unwrap_or_default()
    }

    pub fn rail_track_mut(&mut self, index: usize) -> &mut ScrollTrack {
        if self.rail_scrolls.len() <= index {
            self.rail_scrolls
                .resize_with(index + 1, ScrollTrack::default);
        }
        &mut self.rail_scrolls[index]
    }
}

pub fn history_to_continue_items(entries: Vec<ServerHistoryEntry>) -> Vec<MediaItem> {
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
            MediaItem {
                id: entry.media_id().unwrap_or(0),
                title: entry.title,
                orig_title: None,
                url: entry.url,
                poster_url: entry.poster_url,
                year: None,
                category: None,
                rating: None,
                info,
            }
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
        LoadState::Ready(sections) => {
            let mut blocks: Vec<View<Message>> = Vec::new();
            let mut rail_index = 0usize;
            if !state.continue_watching.is_empty() {
                blocks.push(rail_section(
                    rail_index,
                    &state.rail_track(rail_index),
                    tr!("home-continue-watching"),
                    None,
                    &state.continue_watching,
                    posters,
                ));
                rail_index += 1;
            }
            for section in sections.iter().filter(|sec| !sec.items.is_empty()) {
                let open_all = home_section_path(&section.id)
                    .map(|_| Message::OpenHomeSection(section.id.clone()));
                blocks.push(rail_section(
                    rail_index,
                    &state.rail_track(rail_index),
                    home_section_title(&section.id),
                    open_all,
                    &section.items,
                    posters,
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
    rail: usize,
    track: &ScrollTrack,
    heading: String,
    view_all: Option<Message>,
    items: &[MediaItem],
    posters: &PosterStore,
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
        items,
        posters,
        track,
        Message::OpenMedia,
        move |bounds| Message::HomeRailScroll { rail, bounds },
        move |delta| Message::HomeRailWheel {
            rail,
            delta: Box::new(delta),
        },
    );
    col![header, strip].spacing(8.0).into()
}
