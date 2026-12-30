pub mod actor;
pub mod catalog;
pub mod collections;
pub mod details;
pub mod details_logic;
pub mod favorites;
pub mod history;
pub mod home;
pub mod listing;
pub mod notifications;
pub mod player;
pub mod search;

use crate::api;
use crate::ui::cards::CardEntry;
use meridian_toolkit::ScrollBounds;
use meridian_toolkit::prelude::Scroll;
use movo_core::client::models::MediaItem;
use movo_core::error::ClientError;
use std::collections::HashSet;
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub enum LoadState<T> {
    #[default]
    Idle,
    Loading,
    Ready(T),
    Error(String),
}

/// Shared state for paginated poster grids (Catalog, Collections, Search,
/// Favorites, and generic path listings).
#[derive(Debug)]
pub struct PagedItems {
    pub items: Vec<MediaItem>,
    pub cards: Arc<[CardEntry]>,
    seen_urls: HashSet<String>,
    pub request_id: u64,
    pub next_page: usize,
    pub loading: bool,
    pub loading_more: bool,
    pub has_more: bool,
    pub error: Option<String>,
    pub loaded_once: bool,
    pub scroll_offset: f32,
}

impl Default for PagedItems {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            cards: Arc::from([]),
            seen_urls: HashSet::new(),
            request_id: 0,
            next_page: 0,
            loading: false,
            loading_more: false,
            has_more: false,
            error: None,
            loaded_once: false,
            scroll_offset: 0.0,
        }
    }
}

impl PagedItems {
    pub fn can_load_more(&self) -> bool {
        !self.loading && !self.loading_more && self.has_more && !self.items.is_empty()
    }

    pub fn begin_reload(&mut self) -> (u64, usize) {
        self.request_id = self.request_id.wrapping_add(1);
        self.items.clear();
        self.cards = Arc::from([]);
        self.seen_urls.clear();
        self.next_page = 1;
        self.loading = true;
        self.loading_more = false;
        self.has_more = true;
        self.error = None;
        self.scroll_offset = 0.0;
        (self.request_id, 1)
    }

    pub fn begin_next_page(&mut self) -> Option<(u64, usize)> {
        if self.loading || self.loading_more || !self.has_more {
            return None;
        }
        self.loading_more = true;
        Some((self.request_id, self.next_page))
    }

    pub fn record_scroll(&mut self, bounds: ScrollBounds) -> bool {
        self.scroll_offset = bounds.offset.max(0.0);
        self.should_load_more(bounds)
    }

    pub fn should_load_more(&self, bounds: ScrollBounds) -> bool {
        !self.loading
            && !self.loading_more
            && self.has_more
            && bounds.max_offset > 0.0
            && (bounds.at_end || bounds.offset + 360.0 >= bounds.max_offset)
    }

    /// Returns an optional warning toast message when a follow-up page fails.
    pub fn apply(
        &mut self,
        request_id: u64,
        page: usize,
        result: Result<Vec<MediaItem>, ClientError>,
    ) -> Option<String> {
        if request_id != self.request_id {
            return None;
        }
        self.loading = false;
        self.loading_more = false;
        self.loaded_once = true;
        match result {
            Ok(batch) => {
                let mut added = 0;
                let mut cards: Vec<CardEntry> = self.cards.iter().cloned().collect();
                for item in batch {
                    if self.seen_urls.insert(item.url.clone()) {
                        cards.push(CardEntry::new(item.clone()));
                        self.items.push(item);
                        added += 1;
                    }
                }
                if added == 0 {
                    self.has_more = false;
                } else {
                    self.cards = Arc::from(cards);
                    self.next_page = page + 1;
                }
                self.error = None;
                None
            }
            Err(error) => {
                let message = api::describe(&error);
                if page == 1 && self.items.is_empty() {
                    self.error = Some(message);
                    None
                } else {
                    self.has_more = false;
                    Some(message)
                }
            }
        }
    }

    pub fn reset_idle(&mut self) {
        self.request_id = self.request_id.wrapping_add(1);
        self.items.clear();
        self.cards = Arc::from([]);
        self.seen_urls.clear();
        self.next_page = 1;
        self.loading = false;
        self.loading_more = false;
        self.has_more = false;
        self.error = None;
        self.loaded_once = false;
        self.scroll_offset = 0.0;
    }
}

pub fn restore_scroll<M>(scroller: Scroll<M>, offset: f32, restore_gen: u64) -> Scroll<M> {
    if restore_gen > 0 && offset > 0.0 {
        scroller.jump_to(offset, restore_gen)
    } else {
        scroller
    }
}
