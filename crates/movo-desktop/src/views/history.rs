use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::{CardEntry, poster_box};
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
use crate::ui::states::{error_view, loading_view, signed_out_view};
use crate::views::LoadState;
use meridian_toolkit::{paint, prelude::*, style::DIM};
use movo_core::client::SyncedHistory;
use movo_core::client::models::{MediaItem, ServerHistoryEntry};
use movo_core::storage::history::WatchHistory;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const HISTORY_ROW_HEIGHT: f32 = 88.0;
const HISTORY_ROW_SPACING: f32 = 8.0;
const HISTORY_ROW_STRIDE_Y: f32 = HISTORY_ROW_HEIGHT + HISTORY_ROW_SPACING;
const HISTORY_POSTER_OVERSCAN: usize = 6;
const HISTORY_MAX_WIDTH: f32 = 700.0;

#[derive(Debug, Clone)]
pub struct HistoryRowEntry {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub poster_url: Option<String>,
    pub media: Arc<MediaItem>,
    pub continue_info: Option<String>,
    pub progress: Option<f32>,
    pub is_watched: bool,
}

#[derive(Debug, Default)]
pub struct HistoryState {
    pub entries: LoadState<Arc<Vec<HistoryRowEntry>>>,
    scroll_offset: f32,
    scroll_viewport: f32,
}

impl HistoryState {
    pub fn clear(&mut self) {
        self.entries = LoadState::Idle;
        self.scroll_offset = 0.0;
        self.scroll_viewport = 0.0;
    }

    pub fn set_synced(&mut self, synced: &SyncedHistory) {
        let rows: Vec<HistoryRowEntry> = synced
            .entries
            .iter()
            .map(|entry| build_row_entry(entry, &synced.local))
            .collect();
        self.entries = LoadState::Ready(Arc::new(rows));
    }

    pub fn set_watched(&mut self, id: &str, watched: bool) -> bool {
        let LoadState::Ready(rows) = &mut self.entries else {
            return false;
        };
        let list = Arc::make_mut(rows);
        let Some(entry) = list.iter_mut().find(|item| item.id == id) else {
            return false;
        };
        entry.is_watched = watched;
        true
    }

    pub fn remove_entry(&mut self, id: &str) -> bool {
        let LoadState::Ready(rows) = &mut self.entries else {
            return false;
        };
        let list = Arc::make_mut(rows);
        let before = list.len();
        list.retain(|item| item.id != id);
        list.len() != before
    }

    pub fn continue_cards(&self) -> Vec<CardEntry> {
        let LoadState::Ready(rows) = &self.entries else {
            return Vec::new();
        };
        rows.iter()
            .filter(|entry| !entry.is_watched)
            .take(12)
            .map(|entry| {
                let mut item = (*entry.media).clone();
                item.info = entry.continue_info.clone();
                CardEntry::new(item)
            })
            .collect()
    }

    pub fn is_unloaded(&self) -> bool {
        matches!(self.entries, LoadState::Idle)
    }

    pub fn update_scroll(&mut self, bounds: ScrollBounds) -> bool {
        self.update_scroll_metrics(bounds.offset, bounds.viewport)
    }

    fn update_scroll_metrics(&mut self, offset: f32, viewport: f32) -> bool {
        let before = self.visible_row_span();
        self.scroll_offset = offset;
        self.scroll_viewport = viewport;
        self.visible_row_span() != before
    }

    fn visible_row_span(&self) -> (usize, usize) {
        let LoadState::Ready(rows) = &self.entries else {
            return (0, 0);
        };
        let count = rows.len();
        if count == 0 {
            return (0, 0);
        }
        let viewport = if self.scroll_viewport > 1.0 {
            self.scroll_viewport
        } else {
            900.0
        };
        let first_visible = (self.scroll_offset.max(0.0) / HISTORY_ROW_STRIDE_Y).floor() as usize;
        let last_visible =
            ((self.scroll_offset.max(0.0) + viewport) / HISTORY_ROW_STRIDE_Y).ceil() as usize;
        let start = first_visible.saturating_sub(HISTORY_POSTER_OVERSCAN);
        let end = (last_visible + HISTORY_POSTER_OVERSCAN).min(count);
        (start.min(end), end)
    }

    pub fn visible_poster_urls(&self) -> Vec<&str> {
        let LoadState::Ready(rows) = &self.entries else {
            return Vec::new();
        };
        let (start, end) = self.visible_row_span();
        rows[start..end]
            .iter()
            .filter_map(|entry| entry.poster_url.as_deref())
            .collect()
    }
}

pub fn page(
    state: &HistoryState,
    signed_in: bool,
    posters: &PosterStore,
    narrow: bool,
    bottom_bar: bool,
) -> Page<Message> {
    let title = tr!("nav-history");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);

    if !signed_in {
        return Page::new(signed_out_view(tr!("history-sign-in"), Message::OpenSignIn))
            .title(title)
            .pinned(empty());
    }

    match &state.entries {
        LoadState::Idle | LoadState::Loading => Page::new(loading_view(tr!("history-loading")))
            .title(title)
            .pinned(empty())
            .action(refresh),
        LoadState::Error(message) => Page::new(error_view(
            tr!("history-failed"),
            message,
            Message::RefreshActive,
        ))
        .title(title)
        .pinned(empty())
        .action(refresh),
        LoadState::Ready(entries) if entries.is_empty() => Page::new(empty_state(
            "document-open-recent-symbolic",
            tr!("history-empty"),
        ))
        .title(title)
        .pinned(empty())
        .action(refresh),
        LoadState::Ready(entries) => {
            let rows = Arc::clone(entries);
            let poster_paths = Arc::clone(posters.ready_paths());
            let side_margin = if narrow { 16.0 } else { 24.0 };
            let bottom_pad = if bottom_bar {
                16.0 + NARROW_BAR_CLEARANCE
            } else {
                24.0
            };
            let list = lazy_grid(1, rows.len(), (1.0, HISTORY_ROW_HEIGHT), move |index| {
                history_row(&rows[index], &poster_paths)
            })
            .fit_columns(1, 1)
            .grid_spacing(0.0, HISTORY_ROW_SPACING)
            .clamp(HISTORY_MAX_WIDTH, 400.0)
            .margin(Insets {
                top: 12.0,
                right: side_margin,
                bottom: bottom_pad,
                left: side_margin,
            });
            let scrolled = scroll(Axis::Down, list)
                .on_scrolled_bounds(Message::HistoryScroll)
                .expand()
                .key("history-scroll");
            Page::new(scrolled)
                .title(title)
                .pinned(empty())
                .action(refresh)
        }
    }
}

fn build_row_entry(entry: &ServerHistoryEntry, local: &WatchHistory) -> HistoryRowEntry {
    let progress = entry
        .media_id()
        .and_then(|media_id| local.latest_for(media_id))
        .filter(|saved| {
            saved.duration_secs > 0.0 && saved.position_secs > 1.0 && !saved.is_finished()
        })
        .map(|saved| saved.progress_fraction() as f32);
    HistoryRowEntry {
        id: entry.id.clone(),
        title: entry.title.clone(),
        subtitle: history_subtitle(entry),
        poster_url: entry.poster_url.clone(),
        media: history_media_item(entry),
        continue_info: continue_info(entry),
        progress,
        is_watched: entry.is_watched,
    }
}

fn history_row(entry: &HistoryRowEntry, poster_paths: &HashMap<String, PathBuf>) -> View<Message> {
    let thumb = poster_box(
        entry
            .poster_url
            .as_deref()
            .and_then(|url| poster_paths.get(url))
            .map(Path::new),
        48.0,
        72.0,
        None,
    );
    let (watched_btn, remove_btn) = history_row_actions(entry);
    let open = Message::OpenMedia(Arc::clone(&entry.media));

    let title = label(&entry.title)
        .font(Font::BODY.bold())
        .ellipsize()
        .when(entry.is_watched, |lbl| lbl.opacity(DIM))
        .align(Align::Start, Align::Center)
        .expand_width();
    let subtitle = (!entry.subtitle.is_empty()).then(|| {
        label(&entry.subtitle)
            .font(Font::SMALL)
            .ellipsize()
            .opacity(DIM)
            .align(Align::Start, Align::Center)
            .expand_width()
    });
    let bar = entry.progress.map(|fraction| {
        progress(paint::ACCENT, fraction)
            .expand_width()
            .margin(Insets::default().top(4.0))
    });
    let text_col = col![title, ..subtitle, ..bar]
        .spacing(2.0)
        .align(Align::Fill, Align::Center)
        .expand_width();

    row![
        thumb.align(Align::Center, Align::Center),
        text_col,
        watched_btn.align(Align::Center, Align::Center),
        remove_btn.align(Align::Center, Align::Center),
    ]
    .spacing(12.0)
    .padding(Insets::xy(12.0, 8.0))
    .min_size(0.0, HISTORY_ROW_HEIGHT)
    .max_height(HISTORY_ROW_HEIGHT)
    .background(paint::CARD)
    .border(1.0, paint::CARD_RIM)
    .radius(12.0)
    .hover_background(paint::LIST_ROW_HOVER)
    .pressed_background(paint::LIST_ROW_PRESSED)
    .color_transition(Spring::QUICK)
    .on_press(open)
    .role(Role::Button)
    .accessible_name(&entry.title)
    .when(!entry.subtitle.is_empty(), |card| {
        card.accessible_description(&entry.subtitle)
    })
    .key(entry.id.clone())
    .into()
}

fn history_row_actions(entry: &HistoryRowEntry) -> (View<Message>, View<Message>) {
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

fn continue_info(entry: &ServerHistoryEntry) -> Option<String> {
    match (&entry.info, &entry.additional_info) {
        (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => Some(format!("{a} · {b}")),
        (Some(a), _) if !a.is_empty() => Some(a.clone()),
        (_, Some(b)) if !b.is_empty() => Some(b.clone()),
        _ => entry.date.clone(),
    }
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

#[cfg(test)]
mod tests {
    use super::{HISTORY_ROW_STRIDE_Y, HistoryState};
    use movo_core::client::SyncedHistory;
    use movo_core::client::models::ServerHistoryEntry;
    use movo_core::storage::history::WatchHistory;

    fn sample_synced(count: usize) -> SyncedHistory {
        let entries = (0..count)
            .map(|idx| ServerHistoryEntry {
                id: format!("h-{idx}"),
                title: format!("Title {idx}"),
                url: format!("/films/{idx}-title.html"),
                poster_url: Some(format!("https://cdn.example/poster-{idx}.jpg")),
                info: Some(format!("Season 1, Episode {}", idx + 1)),
                additional_info: None,
                date: Some("2026-01-01".to_owned()),
                is_watched: idx % 5 == 0,
            })
            .collect();
        SyncedHistory {
            entries,
            local: WatchHistory::default(),
        }
    }

    #[test]
    fn visible_poster_urls_stay_bounded_and_advance_with_scroll() {
        let mut state = HistoryState::default();
        state.set_synced(&sample_synced(200));

        let initial = state.visible_poster_urls();
        assert!(initial.len() < 30, "expected bounded initial poster window");
        assert_eq!(
            initial.first().copied(),
            Some("https://cdn.example/poster-0.jpg")
        );

        assert!(!state.update_scroll_metrics(8.0, 900.0));
        assert!(state.update_scroll_metrics(HISTORY_ROW_STRIDE_Y * 40.0, 900.0));
        let scrolled = state.visible_poster_urls();
        assert!(scrolled.contains(&"https://cdn.example/poster-40.jpg"));
        assert!(!scrolled.contains(&"https://cdn.example/poster-0.jpg"));
    }

    #[test]
    fn watched_and_remove_updates_keep_continue_cards_in_sync() {
        let mut state = HistoryState::default();
        state.set_synced(&sample_synced(20));

        assert_eq!(state.continue_cards().len(), 12);
        assert!(state.set_watched("h-1", true));
        assert!(
            !state
                .continue_cards()
                .iter()
                .any(|c| c.item.title == "Title 1")
        );

        assert!(state.remove_entry("h-2"));
        assert!(
            !state
                .continue_cards()
                .iter()
                .any(|c| c.item.title == "Title 2")
        );
    }
}
