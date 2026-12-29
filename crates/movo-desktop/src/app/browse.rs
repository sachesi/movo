use super::{MovoApp, PushedPage};
use crate::api;
use crate::dialogs::{CountryPickerModal, Modal};
use crate::message::{Area, CountryPickerTarget, Message};
use crate::runtime::{self, Guarded, accepts, account_of};
use crate::ui::{country_label_for_code, home_section_path, home_section_title};
use crate::views::actor::ActorState;
use crate::views::collections::collections_to_media;
use crate::views::details::DetailsState;
use crate::views::home::history_to_continue_cards;
use crate::views::listing::ListingState;
use movo_core::client::countries;
use movo_core::client::models::{CatalogCategory, MediaItem};
use std::sync::Arc;

mod library;
mod search;

impl MovoApp {
    pub(super) fn handle_browse(&mut self, message: Message) -> bool {
        match message {
            Message::SelectArea(area) => self.select_area(area),
            Message::CloseSearch => self.close_search(),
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
        if area == Area::Search && self.area != Area::Search {
            self.previous_area = self.area;
        }
        self.area = area;
        self.stack.clear();
        self.ensure_area_loaded(area);
        if area == Area::Search {
            self.sender.focus("search-input");
        }
    }

    fn close_search(&mut self) {
        if self.area != Area::Search || !self.stack.is_empty() {
            return;
        }
        self.search_debounce = None;
        let target = if self.previous_area == Area::Search {
            Area::Home
        } else {
            self.previous_area
        };
        self.select_area(target);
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
        if let Ok(items) = &loaded.result {
            self.ensure_media_posters(items);
        }
        if let Some(warning) = self
            .catalog
            .paged
            .apply(request_id, page, loaded.result.clone())
        {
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
            Err(error) => Err(error.clone()),
        };
        if let Some(warning) = self.collections.paged.apply(request_id, page, mapped) {
            self.toast(warning);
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
        if let Ok(items) = &loaded.result {
            self.ensure_media_posters(items);
        }
        let warning = self.stack.iter_mut().find_map(|entry| match entry {
            PushedPage::Listing(state) if state.id == page_id => {
                state.paged.apply(request_id, page, loaded.result.clone())
            }
            _ => None,
        });
        if let Some(message) = warning {
            self.toast(message);
        }
    }
}
