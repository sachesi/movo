use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::poster_box;
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
use crate::ui::states::{error_view, loading_view, signed_out_view};
use crate::views::LoadState;
use meridian_toolkit::{paint, prelude::*, style::DIM};
use movo_core::client::SyncedHistory;
use movo_core::client::models::{MediaItem, ServerHistoryEntry};
use movo_core::storage::history::WatchHistory;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Default)]
pub struct HistoryState {
    pub entries: LoadState<Vec<ServerHistoryEntry>>,
    pub local: WatchHistory,
}

impl HistoryState {
    pub fn clear(&mut self) {
        self.entries = LoadState::Idle;
        self.local = WatchHistory::default();
    }

    pub fn set_synced(&mut self, synced: &SyncedHistory) {
        self.entries = LoadState::Ready(synced.entries.clone());
        self.local = synced.local.clone();
    }

    pub fn is_unloaded(&self) -> bool {
        matches!(self.entries, LoadState::Idle)
    }
}

pub fn page(
    state: &HistoryState,
    signed_in: bool,
    posters: &PosterStore,
    narrow: bool,
) -> Page<Message> {
    let title = tr!("nav-history");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);

    if !signed_in {
        return Page::new(signed_out_view(tr!("history-sign-in"), Message::OpenSignIn))
            .title(title);
    }

    match &state.entries {
        LoadState::Idle | LoadState::Loading => Page::new(loading_view(tr!("history-loading")))
            .title(title)
            .action(refresh),
        LoadState::Error(message) => Page::new(error_view(
            tr!("history-failed"),
            message,
            Message::RefreshActive,
        ))
        .title(title)
        .action(refresh),
        LoadState::Ready(entries) if entries.is_empty() => Page::new(empty_state(
            "document-open-recent-symbolic",
            tr!("history-empty"),
        ))
        .title(title)
        .action(refresh),
        LoadState::Ready(entries) => {
            let rows = entries
                .iter()
                .map(|entry| history_row(entry, &state.local, posters))
                .collect::<Vec<_>>();
            let list = sections([section("").rows(rows)]).margin(Insets {
                top: 12.0,
                bottom: if narrow { NARROW_BAR_CLEARANCE } else { 0.0 },
                ..Insets::default()
            });
            Page::scrolled(list).title(title).action(refresh)
        }
    }
}

fn history_row(
    entry: &ServerHistoryEntry,
    local: &WatchHistory,
    posters: &PosterStore,
) -> View<Message> {
    let thumb = poster_box(
        entry
            .poster_url
            .as_deref()
            .and_then(|url| posters.path(url))
            .map(Path::new),
        48.0,
        72.0,
        None,
    );
    let subtitle = history_subtitle(entry);
    let (watched_btn, remove_btn) = history_row_actions(entry);
    let open = Message::OpenMedia(history_media_item(entry));
    let fraction = entry
        .media_id()
        .and_then(|media_id| local.latest_for(media_id))
        .filter(|saved| {
            saved.duration_secs > 0.0 && saved.position_secs > 1.0 && !saved.is_finished()
        })
        .map(|saved| saved.progress_fraction() as f32);

    let view: View<Message> = if let Some(fraction) = fraction {
        progress_row(&entry.title, fraction)
            .when(!subtitle.is_empty(), |r| r.subtitle(subtitle))
            .prefix(thumb)
            .suffix(watched_btn)
            .suffix(remove_btn)
            .on_press(open)
            .key(entry.id.clone())
            .into()
    } else {
        list_row(&entry.title)
            .when(!subtitle.is_empty(), |r| r.subtitle(subtitle))
            .prefix(thumb)
            .suffix(watched_btn)
            .suffix(remove_btn)
            .on_press(open)
            .key(entry.id.clone())
            .into()
    };
    if entry.is_watched {
        view.opacity(DIM)
    } else {
        view
    }
}

fn history_row_actions(entry: &ServerHistoryEntry) -> (View<Message>, View<Message>) {
    let watched_btn = icon_button(
        if entry.is_watched {
            "object-select-symbolic"
        } else {
            "radio-symbolic"
        },
        tr!("details-toggle-watched"),
    )
    .flat()
    .when(entry.is_watched, |btn| btn.foreground(paint::ACCENT_TEXT))
    .on_press(Message::HistoryToggleWatched {
        id: entry.id.clone(),
        watched: !entry.is_watched,
    })
    .into();
    let remove_btn = icon_button("user-trash-symbolic", tr!("history-remove-tooltip"))
        .flat()
        .foreground(paint::DESTRUCTIVE_TEXT)
        .on_press(Message::HistoryAskRemove {
            id: entry.id.clone(),
            title: entry.title.clone(),
        })
        .into();
    (watched_btn, remove_btn)
}

fn history_media_item(entry: &ServerHistoryEntry) -> Arc<MediaItem> {
    Arc::new(MediaItem {
        id: entry.media_id().unwrap_or(0),
        title: entry.title.clone(),
        orig_title: None,
        url: entry.url.clone(),
        poster_url: entry.poster_url.clone(),
        year: None,
        category: None,
        rating: None,
        info: entry.info.clone(),
    })
}

fn history_subtitle(entry: &ServerHistoryEntry) -> String {
    [
        entry.info.as_deref(),
        entry.additional_info.as_deref(),
        entry.date.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" · ")
}
