use super::super::MovoApp;
use crate::api;
use crate::dialogs::Modal;
use crate::message::Message;
use crate::runtime::{self, Guarded, accepts, account_of};
use crate::views::LoadState;
use movo_core::client::SyncedHistory;
use movo_core::client::models::MediaItem;
use movo_core::storage::seen_notifications::SeenNotifications;
use std::sync::Arc;

impl MovoApp {
    pub(super) fn handle_library(&mut self, message: Message) -> bool {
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

    pub(in crate::app) fn load_favorites_categories(&mut self) {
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

    pub(in crate::app) fn load_history(&mut self) {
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

    pub(in crate::app) fn load_notifications(&mut self) {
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
}
