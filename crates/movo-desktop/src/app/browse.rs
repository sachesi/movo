use super::{MovoApp, PushedPage};
use crate::api;
use crate::dialogs::{CountryPickerModal, Modal, SearchFiltersModal};
use crate::i18n::tr;
use crate::message::{Area, CountryPickerTarget, Message};
use crate::runtime::{self, Guarded, accepts, account_of};
use crate::ui::{country_label_for_code, home_section_path, home_section_title};
use crate::views::LoadState;
use crate::views::actor::ActorState;
use crate::views::collections::collections_to_media;
use crate::views::details::DetailsState;
use crate::views::home::history_to_continue_cards;
use crate::views::listing::ListingState;
use movo_core::client::SyncedHistory;
use movo_core::client::countries;
use movo_core::client::models::{CatalogCategory, MediaItem};
use movo_core::error::ClientError;
use movo_core::storage::search_history::SearchHistory;
use movo_core::storage::seen_notifications::SeenNotifications;
use std::sync::Arc;
use std::time::Duration;

const SEARCH_DEBOUNCE: Duration = Duration::from_millis(300);
const MIN_SUGGESTION_CHARS: usize = 2;

impl MovoApp {
    pub(super) fn handle_browse(&mut self, message: Message) -> bool {
        match message {
            Message::SelectArea(area) => self.select_area(area),
            Message::RefreshActive => self.refresh_active(),
            Message::OpenMedia(item) => self.push_details(item.title.clone(), item.url.clone()),
            Message::OpenPath { title, path } => self.push_listing(title, path),
            Message::OpenActor { name, url } => self.push_actor(name, url),
            Message::PopTo(remaining) => {
                let target = remaining.saturating_sub(1);
                if self.stack.len() == target {
                    return false;
                }
                self.stack.truncate(target);
            }
            Message::HomeLoaded {
                request_id,
                sections,
                continue_watching,
            } => self.on_home_loaded(request_id, sections, continue_watching),
            Message::HomePageScroll(bounds) => {
                if self.home.update_scroll(bounds) {
                    return self.ensure_visible_home_posters();
                }
                return false;
            }
            Message::OpenHomeSection(id) => {
                if let Some(path) = home_section_path(&id) {
                    self.push_listing(home_section_title(&id), path.to_owned());
                }
            }
            Message::CatalogCategory(_)
            | Message::CatalogSort(_)
            | Message::CatalogCountry(_)
            | Message::CatalogScroll(_)
            | Message::CatalogPageLoaded { .. }
            | Message::CollectionsScroll(_)
            | Message::CollectionsPageLoaded { .. }
            | Message::ListingScroll { .. }
            | Message::ListingPageLoaded { .. }
            | Message::OpenCountryPicker(_)
            | Message::CountryPickerQuery(_)
            | Message::CountryPickerPick(_) => return self.handle_catalog_and_lists(message),
            Message::SearchQueryChanged(_)
            | Message::SearchDebounceFired { .. }
            | Message::SearchSubmit
            | Message::SearchPickQuery(_)
            | Message::SearchClearRecent
            | Message::SearchRecentLoaded(_)
            | Message::SearchRecentCleared(_)
            | Message::SearchSuggestionsLoaded { .. }
            | Message::SearchScroll(_)
            | Message::SearchPageLoaded { .. }
            | Message::OpenSearchFilters
            | Message::SearchFiltersLoaded(_)
            | Message::SearchFilterCategory(_)
            | Message::SearchFilterGenre(_)
            | Message::SearchFilterYear(_)
            | Message::ApplySearchFilters => return self.handle_search(message),
            _ => return self.handle_library(message),
        }
        true
    }

    fn handle_catalog_and_lists(&mut self, message: Message) -> bool {
        match message {
            Message::CatalogCategory(category) => {
                self.catalog.category = category;
                self.reload_catalog();
            }
            Message::CatalogSort(sort) => {
                self.catalog.sort = sort;
                self.reload_catalog();
            }
            Message::CatalogCountry(country) => {
                self.catalog.country = country;
                self.reload_catalog();
            }
            Message::CatalogScroll(bounds) => {
                if self.catalog.paged.should_load_more(bounds)
                    && let Some((request_id, page)) = self.catalog.paged.begin_next_page()
                {
                    self.request_catalog_page(request_id, page);
                    return true;
                }
                return false;
            }
            Message::CatalogPageLoaded {
                request_id,
                page,
                loaded,
            } => self.on_catalog_page(request_id, page, loaded),
            Message::CollectionsScroll(bounds) => {
                if self.collections.paged.should_load_more(bounds)
                    && let Some((request_id, page)) = self.collections.paged.begin_next_page()
                {
                    self.request_collections_page(request_id, page);
                    return true;
                }
                return false;
            }
            Message::CollectionsPageLoaded {
                request_id,
                page,
                loaded,
            } => self.on_collections_page(request_id, page, loaded),
            Message::ListingScroll { page_id, bounds } => {
                return self.on_listing_scroll(page_id, bounds);
            }
            Message::ListingPageLoaded {
                page_id,
                request_id,
                page,
                loaded,
            } => self.on_listing_page(page_id, request_id, page, loaded),
            Message::OpenCountryPicker(target) => {
                let selected = match target {
                    CountryPickerTarget::Catalog => self.catalog.country.clone(),
                    CountryPickerTarget::Search => None,
                };
                self.modal = Some(Modal::CountryPicker(CountryPickerModal {
                    target,
                    query: String::new(),
                    selected,
                }));
            }
            Message::CountryPickerQuery(query) => {
                if let Some(Modal::CountryPicker(picker)) = &mut self.modal {
                    picker.query = query;
                }
            }
            Message::CountryPickerPick(code) => self.on_country_picked(code),
            _ => {}
        }
        true
    }

    fn select_area(&mut self, area: Area) {
        self.area = area;
        self.stack.clear();
        self.ensure_area_loaded(area);
        if area == Area::Search {
            self.sender.focus("search-input");
        }
    }

    pub(super) fn ensure_area_loaded(&mut self, area: Area) {
        match area {
            Area::Home if self.home.is_unloaded() => self.load_home(),
            Area::Catalog if !self.catalog.paged.loaded_once && !self.catalog.paged.loading => {
                self.reload_catalog();
            }
            Area::Collections
                if !self.collections.paged.loaded_once && !self.collections.paged.loading =>
            {
                self.reload_collections();
            }
            Area::Search => self.load_search_recent(),
            Area::Favorites
                if self.client.user().is_some()
                    && self.favorites.categories.is_empty()
                    && !self.favorites.loading_categories =>
            {
                self.load_favorites_categories();
            }
            Area::History if self.client.user().is_some() && self.history.is_unloaded() => {
                self.load_history();
            }
            Area::Notifications
                if self.client.user().is_some() && self.notifications.is_unloaded() =>
            {
                self.load_notifications();
            }
            _ => {}
        }
    }

    fn refresh_active(&mut self) {
        self.posters.retry_failed();
        if let Some(pushed) = self.stack.last_mut() {
            match pushed {
                PushedPage::Details(state) => {
                    let (id, url) = (state.id, state.url.clone());
                    self.load_details(id, url);
                }
                PushedPage::Listing(state) => {
                    let (id, path) = (state.id, state.path.clone());
                    let (request_id, page) = state.paged.begin_reload();
                    self.request_listing_page(id, request_id, path, page);
                }
                PushedPage::Actor(state) => {
                    let (id, url) = (state.id, state.url.clone());
                    self.load_actor(id, url);
                }
            }
            return;
        }
        match self.area {
            Area::Home => self.load_home(),
            Area::Catalog => self.reload_catalog(),
            Area::Collections => self.reload_collections(),
            Area::Search => {
                if !self.search.submitted_query.is_empty() {
                    self.start_search(self.search.submitted_query.clone());
                } else {
                    self.load_search_recent();
                }
            }
            Area::Favorites => self.load_favorites_categories(),
            Area::History => self.load_history(),
            Area::Notifications => self.load_notifications(),
        }
    }

    pub(super) fn push_details(&mut self, title: String, url: String) {
        let id = self.alloc_page_id();
        self.stack
            .push(PushedPage::Details(Box::new(DetailsState::new(
                id,
                title,
                url.clone(),
            ))));
        self.load_details(id, url);
    }

    pub(super) fn push_listing(&mut self, title: String, path: String) {
        let id = self.alloc_page_id();
        let mut state = ListingState::new(id, title, path.clone());
        let (request_id, page) = state.paged.begin_reload();
        self.stack.push(PushedPage::Listing(state));
        self.request_listing_page(id, request_id, path, page);
    }

    pub(super) fn push_actor(&mut self, name: String, url: String) {
        let id = self.alloc_page_id();
        self.stack
            .push(PushedPage::Actor(ActorState::new(id, name, url.clone())));
        self.load_actor(id, url);
    }

    pub(super) fn load_home(&mut self) {
        let request_id = self.home.begin_load();
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let remote = self.remote.clone();
        runtime::spawn_async(
            remote,
            async move {
                let (sections_res, history_res) =
                    tokio::join!(async { client.home().await }, async {
                        if account.is_some() {
                            client.fetch_history().await
                        } else {
                            Ok(Vec::new())
                        }
                    });
                (
                    Guarded {
                        account: account.clone(),
                        result: sections_res,
                    },
                    Guarded {
                        account,
                        result: history_res,
                    },
                )
            },
            move |(sections, continue_watching)| Message::HomeLoaded {
                request_id,
                sections: Arc::new(sections),
                continue_watching: Arc::new(continue_watching),
            },
        );
    }

    fn on_home_loaded(
        &mut self,
        request_id: u64,
        sections: Arc<Guarded<Vec<movo_core::client::models::HomeSection>>>,
        continue_watching: Arc<Guarded<Vec<movo_core::client::models::ServerHistoryEntry>>>,
    ) {
        if !accepts(&self.client, &sections.account) {
            self.notify_session_ended();
            return;
        }
        if request_id != self.home.request_id {
            return;
        }
        match &sections.result {
            Ok(list) => {
                self.home.set_sections(list.clone());
            }
            Err(error) => {
                self.home.set_error(api::describe(error));
            }
        }
        if let Ok(history) = &continue_watching.result {
            self.home
                .set_continue_watching(history_to_continue_cards(history));
        } else {
            self.home.set_continue_watching(Vec::new());
        }
        let _ = self.ensure_visible_home_posters();
    }

    fn ensure_visible_home_posters(&mut self) -> bool {
        let urls: Vec<String> = self
            .home
            .visible_poster_urls()
            .into_iter()
            .map(str::to_owned)
            .collect();
        self.posters
            .ensure(urls.iter().map(String::as_str), &self.remote)
    }

    fn ensure_visible_history_posters(&mut self) -> bool {
        let urls: Vec<String> = self
            .history
            .visible_poster_urls()
            .into_iter()
            .map(str::to_owned)
            .collect();
        self.posters
            .ensure(urls.iter().map(String::as_str), &self.remote)
    }

    pub(super) fn reload_catalog(&mut self) {
        let (request_id, page) = self.catalog.paged.begin_reload();
        self.request_catalog_page(request_id, page);
    }

    fn request_catalog_page(&self, request_id: u64, page: usize) {
        let client = Arc::clone(&self.client);
        let category = self.catalog.category;
        let sort = self.catalog.sort;
        let country = self.catalog.country.clone();
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move {
                client
                    .fetch_catalog_filtered(category, Some(sort), country.as_deref(), page)
                    .await
            },
            move |loaded| Message::CatalogPageLoaded {
                request_id,
                page,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_catalog_page(
        &mut self,
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        let mapped = match &loaded.result {
            Ok(items) => {
                self.ensure_media_posters(items);
                Ok(items.clone())
            }
            Err(error) => Err(api::describe(error)),
        };
        if let Some(warning) = self.catalog.paged.apply(request_id, page, mapped) {
            self.toast(warning);
        }
    }

    fn reload_collections(&mut self) {
        let (request_id, page) = self.collections.paged.begin_reload();
        self.request_collections_page(request_id, page);
    }

    fn request_collections_page(&self, request_id: u64, page: usize) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.fetch_collections(page).await },
            move |loaded| Message::CollectionsPageLoaded {
                request_id,
                page,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_collections_page(
        &mut self,
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<movo_core::client::models::Collection>>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        let mapped = match &loaded.result {
            Ok(items) => {
                let media = collections_to_media(items.clone());
                self.ensure_media_posters(&media);
                Ok(media)
            }
            Err(error) => Err(api::describe(error)),
        };
        if let Some(warning) = self.collections.paged.apply(request_id, page, mapped) {
            self.toast(warning);
        }
    }

    fn handle_search(&mut self, message: Message) -> bool {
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

    pub(super) fn start_search(&mut self, raw_query: String) {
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
                    let _ = SearchHistory::add_for(&user_id, &term);
                    SearchHistory::load(&user_id).map(|history| history.values)
                },
                move |outcome| {
                    let result = outcome
                        .unwrap_or_else(|| Err(tr!("search-load-stopped")))
                        .map_err(ClientError::from);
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
        let mapped = match &loaded.result {
            Ok(items) => {
                self.ensure_media_posters(items);
                Ok(items.clone())
            }
            Err(error) => Err(api::describe(error)),
        };
        if let Some(warning) = self.search.paged.apply(request_id, page, mapped) {
            self.toast(warning);
        }
    }

    pub(super) fn load_search_recent(&mut self) {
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
                let result = outcome
                    .unwrap_or_else(|| Err(tr!("search-load-stopped")))
                    .map_err(ClientError::from);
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
                let result = outcome
                    .unwrap_or_else(|| Err(tr!("search-clear-stopped")))
                    .map_err(ClientError::from);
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

    fn on_country_picked(&mut self, code: Option<String>) {
        let target = match &self.modal {
            Some(Modal::CountryPicker(picker)) => Some(picker.target),
            _ => None,
        };
        self.modal = None;
        match target {
            Some(CountryPickerTarget::Catalog) => {
                self.catalog.country = code;
                self.reload_catalog();
            }
            Some(CountryPickerTarget::Search) => {
                if let Some(code) = code
                    && let Some(path) = countries::provider_path(&code)
                {
                    self.push_listing(country_label_for_code(&code), path);
                } else {
                    self.catalog.category = CatalogCategory::All;
                    self.catalog.country = None;
                    self.area = Area::Catalog;
                    self.stack.clear();
                    self.reload_catalog();
                }
            }
            None => {}
        }
    }

    fn handle_library(&mut self, message: Message) -> bool {
        match message {
            Message::FavoritesCategory(idx) => {
                let selected = self.favorites.categories.get(idx).and_then(|cat| cat.id);
                if selected != self.favorites.selected {
                    self.favorites.selected = selected;
                    let (request_id, page) = self.favorites.paged.begin_reload();
                    self.request_favorites_page(request_id, page);
                }
            }
            Message::FavoritesScroll(bounds) => {
                if self.favorites.paged.should_load_more(bounds)
                    && let Some((request_id, page)) = self.favorites.paged.begin_next_page()
                {
                    self.request_favorites_page(request_id, page);
                    return true;
                }
                return false;
            }
            Message::FavoritesCategoriesLoaded(loaded) => self.on_favorites_categories(loaded),
            Message::FavoritesPageLoaded {
                request_id,
                page,
                loaded,
            } => self.on_favorites_page(request_id, page, loaded),
            Message::HistoryLoaded(loaded) => self.on_history_loaded(loaded),
            Message::HistoryScroll(bounds) => {
                if self.history.update_scroll(bounds) {
                    return self.ensure_visible_history_posters();
                }
                return false;
            }
            Message::HistoryToggleWatched { id, watched } => {
                self.toggle_history_watched(id, watched)
            }
            Message::HistoryWatchedUpdated {
                id,
                watched,
                loaded,
            } => self.on_history_watched(id, watched, loaded),
            Message::HistoryAskRemove { id, title } => {
                self.modal = Some(Modal::RemoveHistoryConfirm { id, title });
            }
            Message::HistoryConfirmRemove(id) => {
                self.modal = None;
                self.remove_history_entry(id);
            }
            Message::HistoryRemoved { id, loaded } => self.on_history_removed(id, loaded),
            Message::NotificationsLoaded { seen, loaded } => {
                self.on_notifications_loaded(seen, loaded)
            }
            Message::NotificationOpen { title, url } => self.on_notification_open(title, url),
            _ => {}
        }
        true
    }

    pub(super) fn load_favorites_categories(&mut self) {
        if self.client.user().is_none() {
            self.favorites.clear();
            return;
        }
        self.favorites.loading_categories = true;
        self.favorites.categories_error = None;
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            |client| async move { client.fetch_favorites_categories().await },
            |loaded| Message::FavoritesCategoriesLoaded(Arc::new(loaded)),
        );
    }

    fn on_favorites_categories(
        &mut self,
        loaded: Arc<Guarded<Vec<movo_core::client::models::FavoritesCollection>>>,
    ) {
        self.favorites.loading_categories = false;
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        match &loaded.result {
            Ok(categories) => {
                self.favorites.categories = categories.clone();
                if !categories
                    .iter()
                    .any(|cat| cat.id == self.favorites.selected)
                {
                    self.favorites.selected = categories.first().and_then(|cat| cat.id);
                }
                let (request_id, page) = self.favorites.paged.begin_reload();
                self.request_favorites_page(request_id, page);
            }
            Err(error) => {
                self.favorites.categories_error = Some(api::describe(error));
            }
        }
    }

    fn request_favorites_page(&self, request_id: u64, page: usize) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let category = self.favorites.selected;
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.fetch_favorites_page(category, page).await },
            move |loaded| Message::FavoritesPageLoaded {
                request_id,
                page,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_favorites_page(
        &mut self,
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        let mapped = match &loaded.result {
            Ok(items) => {
                self.ensure_media_posters(items);
                Ok(items.clone())
            }
            Err(error) => Err(api::describe(error)),
        };
        if let Some(warning) = self.favorites.paged.apply(request_id, page, mapped) {
            self.toast(warning);
        }
    }

    pub(super) fn load_history(&mut self) {
        if self.client.user().is_none() {
            self.history.clear();
            return;
        }
        self.history.entries = LoadState::Loading;
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            |client| async move { client.sync_history().await },
            |loaded| Message::HistoryLoaded(Arc::new(loaded)),
        );
    }

    fn on_history_loaded(&mut self, loaded: Arc<Guarded<SyncedHistory>>) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        match &loaded.result {
            Ok(synced) => {
                self.history.set_synced(synced);
                self.home
                    .set_continue_watching(self.history.continue_cards());
                let _ = self.ensure_visible_history_posters();
                let _ = self.ensure_visible_home_posters();
            }
            Err(error) => {
                self.history.entries = LoadState::Error(api::describe(error));
            }
        }
    }

    fn toggle_history_watched(&self, id: String, watched: bool) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let requested = id.clone();
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.set_history_watched(&requested, watched).await },
            move |loaded| Message::HistoryWatchedUpdated {
                id,
                watched,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_history_watched(&mut self, id: String, watched: bool, loaded: Arc<Guarded<()>>) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        match &loaded.result {
            Ok(()) => {
                if self.history.set_watched(&id, watched) {
                    self.home
                        .set_continue_watching(self.history.continue_cards());
                }
            }
            Err(error) => self.toast(api::describe(error)),
        }
    }

    fn remove_history_entry(&self, id: String) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let requested = id.clone();
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.remove_history(&requested).await },
            move |loaded| Message::HistoryRemoved {
                id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_history_removed(&mut self, id: String, loaded: Arc<Guarded<()>>) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        match &loaded.result {
            Ok(()) => {
                if self.history.remove_entry(&id) {
                    self.home
                        .set_continue_watching(self.history.continue_cards());
                }
            }
            Err(error) => self.toast(api::describe(error)),
        }
    }

    pub(super) fn load_notifications(&mut self) {
        let Some(user) = self.client.user() else {
            self.notifications.clear();
            self.refresh_tray();
            return;
        };
        self.notifications.groups = LoadState::Loading;
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let user_id = user.user_id;
        runtime::spawn_async(
            self.remote.clone(),
            async move {
                let seen = tokio::task::spawn_blocking(move || SeenNotifications::load(&user_id))
                    .await
                    .unwrap_or_default();
                let result = client.account_data().await;
                (seen, Guarded { account, result })
            },
            |(seen, loaded)| Message::NotificationsLoaded {
                seen: Arc::new(seen),
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_notifications_loaded(
        &mut self,
        seen: Arc<SeenNotifications>,
        loaded: Arc<Guarded<movo_core::client::models::AccountData>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        self.notifications.seen = (*seen).clone();
        match &loaded.result {
            Ok(data) => {
                self.notifications.set_groups(data.notifications.clone());
                self.refresh_tray();
            }
            Err(error) => {
                self.notifications.groups = LoadState::Error(api::describe(error));
            }
        }
    }

    fn on_notification_open(&mut self, title: String, url: String) {
        if let Some(user) = self.client.user() {
            let listed = self.notifications.listed_urls.clone();
            self.notifications.seen.urls.insert(url.clone());
            self.notifications
                .seen
                .urls
                .retain(|seen_url| listed.contains(seen_url));
            self.refresh_tray();
            let user_id = user.user_id;
            let seen_url = url.clone();
            runtime::runtime().spawn(async move {
                let _ = tokio::task::spawn_blocking(move || {
                    if let Err(error) =
                        SeenNotifications::mark_seen_for(&user_id, &seen_url, &listed)
                    {
                        tracing::warn!("Could not record opened notification: {error}");
                    }
                })
                .await;
            });
        }
        self.push_details(title, url);
    }

    fn request_listing_page(&self, page_id: u64, request_id: u64, path: String, page: usize) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.fetch_path(&path, page).await },
            move |loaded| Message::ListingPageLoaded {
                page_id,
                request_id,
                page,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_listing_scroll(&mut self, page_id: u64, bounds: meridian_toolkit::ScrollBounds) -> bool {
        let next = self.stack.iter_mut().find_map(|page| match page {
            PushedPage::Listing(state)
                if state.id == page_id && state.paged.should_load_more(bounds) =>
            {
                state
                    .paged
                    .begin_next_page()
                    .map(|(req, num)| (req, state.path.clone(), num))
            }
            _ => None,
        });
        if let Some((request_id, path, page)) = next {
            self.request_listing_page(page_id, request_id, path, page);
            return true;
        }
        false
    }

    fn on_listing_page(
        &mut self,
        page_id: u64,
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        let mapped = match &loaded.result {
            Ok(items) => {
                self.ensure_media_posters(items);
                Ok(items.clone())
            }
            Err(error) => Err(api::describe(error)),
        };
        let warning = self.stack.iter_mut().find_map(|entry| match entry {
            PushedPage::Listing(state) if state.id == page_id => {
                state.paged.apply(request_id, page, mapped.clone())
            }
            _ => None,
        });
        if let Some(message) = warning {
            self.toast(message);
        }
    }
}
