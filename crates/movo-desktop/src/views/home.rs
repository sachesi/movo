use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::poster_rail;
use crate::ui::states::{error_view, loading_view};
use crate::ui::{PAGE_MARGIN, home_section_path, home_section_title};
use crate::views::LoadState;
use meridian_toolkit::prelude::*;
use movo_core::client::models::{HomeSection, MediaItem, ServerHistoryEntry};

#[derive(Debug, Default)]
pub struct HomeState {
    pub sections: LoadState<Vec<HomeSection>>,
    pub continue_watching: Vec<MediaItem>,
}

impl HomeState {
    pub fn is_unloaded(&self) -> bool {
        matches!(self.sections, LoadState::Idle)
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

pub fn page(state: &HomeState, posters: &PosterStore) -> Page<Message> {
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
            if !state.continue_watching.is_empty() {
                blocks.push(rail_section(
                    tr!("home-continue-watching"),
                    None,
                    &state.continue_watching,
                    posters,
                ));
            }
            for section in sections.iter().filter(|sec| !sec.items.is_empty()) {
                let open_all = home_section_path(&section.id)
                    .map(|_| Message::OpenHomeSection(section.id.clone()));
                blocks.push(rail_section(
                    home_section_title(&section.id),
                    open_all,
                    &section.items,
                    posters,
                ));
            }
            if blocks.is_empty() {
                Page::new(empty_state("user-home-symbolic", tr!("home-empty")))
                    .title(title)
                    .action(refresh)
            } else {
                let body = column(blocks).spacing(24.0).margin(Insets::y(16.0));
                Page::scrolled(body).title(title).action(refresh)
            }
        }
    }
}

fn rail_section(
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

    col![header, poster_rail(items, posters, Message::OpenMedia)]
        .spacing(8.0)
        .into()
}
