use super::super::MovoApp;
use crate::api;
use crate::dialogs::{Modal, SearchFiltersModal};
use crate::i18n::tr;
use crate::message::Message;
use crate::runtime::{self, Guarded, accepts, account_of};
use crate::views::LoadState;
use movo_core::client::models::MediaItem;
use movo_core::error::{ClientError, ErrorKind};
use movo_core::storage::search_history::SearchHistory;
use std::sync::Arc;
use std::time::Duration;

const SEARCH_DEBOUNCE: Duration = Duration::from_millis(300);
const MIN_SUGGESTION_CHARS: usize = 2;

impl MovoApp {
    pub(super) fn handle_search(&mut self, message: Message) -> bool {
        match message {
            Message::SearchQueryChanged(query) => self.on_search_query_changed(query),
            Message::SearchDebounceFired { query_id, query } => {
                if query_id == self.search.query_id {
                    self.start_search(query);
                }
            }
            Message::SearchSubmit => {
                self.search_debounce = None;
                self.search.query_id = self.search.query_id.wrapping_add(1);
                self.start_search(self.search.query.clone());
            }
            Message::SearchPickQuery(query) => {
                self.search.query = query.clone();
                self.search_debounce = None;
                self.search.query_id = self.search.query_id.wrapping_add(1);
                self.start_search(query);
            }
            Message::SearchClearRecent => self.clear_search_recent(),
            Message::SearchRecentLoaded(loaded) => {
                if accepts(&self.client, &loaded.account)
                    && let Ok(recent) = &loaded.result
                {
                    self.search.recent = recent.clone();
                }
            }
            Message::SearchRecentCleared(loaded) => {
                if !accepts(&self.client, &loaded.account) {
                    self.notify_session_ended();
                } else if let Err(error) = &loaded.result {
                    self.toast(api::describe(error));
                }
            }
            Message::SearchSuggestionsLoaded { query_id, loaded } => {
                if !accepts(&self.client, &loaded.account) {
                    self.notify_session_ended();
                } else if query_id == self.search.query_id {
                    self.search.suggestions = loaded.result.clone().unwrap_or_default();
                }
            }
            Message::SearchScroll(bounds) => {
                if self.search.paged.should_load_more(bounds)
                    && let Some((request_id, page)) = self.search.paged.begin_next_page()
                {
                    self.request_search_page(request_id, page);
                    return true;
                }
                return false;
            }
            Message::SearchPageLoaded {
                request_id,
                page,
                loaded,
            } => self.on_search_page(request_id, page, loaded),
            _ => self.handle_search_filters(message),
        }
        true
    }

    fn on_search_query_changed(&mut self, query: String) {
        self.search.query = query.clone();
        self.search.query_id = self.search.query_id.wrapping_add(1);
        let query_id = self.search.query_id;
        if query.trim().is_empty() {
            self.search_debounce = None;
            self.search.submitted_query.clear();
            self.search.suggestions.clear();
            self.search.paged.reset_idle();
        } else {
            self.search_debounce = Some(self.sender.after(
                SEARCH_DEBOUNCE,
                Message::SearchDebounceFired { query_id, query },
            ));
        }
    }

    fn handle_search_filters(&mut self, message: Message) {
        match message {
            Message::OpenSearchFilters => self.open_search_filters(),
            Message::SearchFiltersLoaded(loaded) => self.on_search_filters_loaded(loaded),
            Message::SearchFilterCategory(idx) => {
                if let Some(Modal::SearchFilters(state)) = &mut self.modal {
                    state.category_idx = idx;
                    state.genre_idx = 0;
                    state.year_idx = 0;
                }
            }
            Message::SearchFilterGenre(idx) => {
                if let Some(Modal::SearchFilters(state)) = &mut self.modal {
                    state.genre_idx = idx;
                }
            }
            Message::SearchFilterYear(idx) => {
                if let Some(Modal::SearchFilters(state)) = &mut self.modal {
                    state.year_idx = idx;
                }
            }
            Message::ApplySearchFilters => self.apply_search_filters(),
            _ => {}
        }
    }

    pub(in crate::app) fn start_search(&mut self, raw_query: String) {
        let trimmed = raw_query.trim().to_owned();
        self.search.submitted_query = trimmed.clone();
        if trimmed.is_empty() {
            self.search.suggestions.clear();
            self.search.paged.reset_idle();
            return;
        }
        let (request_id, page) = self.search.paged.begin_reload();
        self.request_search_page(request_id, page);
        if trimmed.chars().count() >= MIN_SUGGESTION_CHARS {
            let query_id = self.search.query_id;
            let client = Arc::clone(&self.client);
            let account = account_of(&client);
            let term = trimmed.clone();
            runtime::spawn_guarded(
                self.remote.clone(),
                client,
                account,
                move |client| async move { client.search_suggestions(&term).await },
                move |loaded| Message::SearchSuggestionsLoaded {
                    query_id,
                    loaded: Arc::new(loaded),
                },
            );
        }
        if let Some(user) = self.client.user() {
            let account = account_of(&self.client);
            let user_id = user.user_id;
            let term = trimmed;
            runtime::spawn_blocking(
                self.remote.clone(),
                move || {
                    if let Err(error) = SearchHistory::add_for(&user_id, &term) {
                        tracing::warn!("Could not save search history: {error}");
                    }
                    SearchHistory::load(&user_id).map(|history| history.values)
                },
                move |outcome| {
                    let result = match outcome {
                        Some(res) => res.map_err(ClientError::from),
                        None => Err(ClientError::new(
                            ErrorKind::Other,
                            tr!("search-load-stopped"),
                        )),
                    };
                    Message::SearchRecentLoaded(Arc::new(Guarded { account, result }))
                },
            );
        }
    }

    fn request_search_page(&self, request_id: u64, page: usize) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let query = self.search.submitted_query.clone();
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.search_full(&query, page).await },
            move |loaded| Message::SearchPageLoaded {
                request_id,
                page,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_search_page(
        &mut self,
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        if let Ok(items) = &loaded.result {
            self.ensure_media_posters(items);
        }
        if let Some(warning) = self
            .search
            .paged
            .apply(request_id, page, loaded.result.clone())
        {
            self.toast(warning);
        }
    }

    pub(in crate::app) fn load_search_recent(&mut self) {
        let Some(user) = self.client.user() else {
            self.search.recent.clear();
            return;
        };
        let account = account_of(&self.client);
        let user_id = user.user_id;
        runtime::spawn_blocking(
            self.remote.clone(),
            move || SearchHistory::load(&user_id).map(|history| history.values),
            move |outcome| {
                let result = match outcome {
                    Some(res) => res.map_err(ClientError::from),
                    None => Err(ClientError::new(
                        ErrorKind::Other,
                        tr!("search-load-stopped"),
                    )),
                };
                Message::SearchRecentLoaded(Arc::new(Guarded { account, result }))
            },
        );
    }

    fn clear_search_recent(&mut self) {
        self.search.recent.clear();
        let Some(user) = self.client.user() else {
            return;
        };
        let account = account_of(&self.client);
        let user_id = user.user_id;
        runtime::spawn_blocking(
            self.remote.clone(),
            move || SearchHistory::clear_for(&user_id),
            move |outcome| {
                let result = match outcome {
                    Some(res) => res.map_err(ClientError::from),
                    None => Err(ClientError::new(
                        ErrorKind::Other,
                        tr!("search-clear-stopped"),
                    )),
                };
                Message::SearchRecentCleared(Arc::new(Guarded { account, result }))
            },
        );
    }

    fn open_search_filters(&mut self) {
        self.modal = Some(Modal::SearchFilters(SearchFiltersModal {
            data: LoadState::Loading,
            category_idx: 0,
            genre_idx: 0,
            year_idx: 0,
        }));
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            |client| async move { client.search_filters().await },
            |loaded| Message::SearchFiltersLoaded(Arc::new(loaded)),
        );
    }

    fn on_search_filters_loaded(
        &mut self,
        loaded: Arc<Guarded<Vec<movo_core::client::models::SearchFilter>>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        if let Some(Modal::SearchFilters(state)) = &mut self.modal {
            state.data = match &loaded.result {
                Ok(filters) => LoadState::Ready(filters.clone()),
                Err(error) => LoadState::Error(api::describe(error)),
            };
        }
    }

    fn apply_search_filters(&mut self) {
        let chosen = match &self.modal {
            Some(Modal::SearchFilters(state)) => match &state.data {
                LoadState::Ready(filters) => filters.get(state.category_idx).map(|filter| {
                    let genre = state
                        .genre_idx
                        .checked_sub(1)
                        .and_then(|idx| filter.genres.get(idx));
                    let year = state
                        .year_idx
                        .checked_sub(1)
                        .and_then(|idx| filter.years.get(idx));
                    let (title, path) = match (genre, year) {
                        (Some(g), Some(y)) => (
                            format!("{} · {}", g.name, y.name),
                            format!("{}{}/", g.url.trim_end_matches('/'), y.url),
                        ),
                        (Some(g), None) => (g.name.clone(), g.url.clone()),
                        (None, Some(y)) => (format!("{} · {}", filter.name, y.name), y.url.clone()),
                        (None, None) => (filter.name.clone(), filter.path.clone()),
                    };
                    (title, path)
                }),
                _ => None,
            },
            _ => None,
        };
        self.modal = None;
        if let Some((title, path)) = chosen {
            self.push_listing(title, path);
        }
    }
}
