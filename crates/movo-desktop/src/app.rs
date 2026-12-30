mod browse;
mod builtin_player;
mod details;
mod playback;
mod settings;
#[cfg(test)]
mod tests;

use crate::dialogs::{Modal, render_modal};
use crate::i18n::tr;
use crate::message::{Area, Message};
use crate::playback::builtin::{BuiltinPlayerSession, PlayerMode, PlayerOpenedPayload};
use crate::posters::PosterStore;
use crate::runtime;
use crate::ui::navigation::apply_root_chrome;
use crate::views::{
    actor::{self, ActorState},
    catalog::{self, CatalogState},
    collections::{self, CollectionsState},
    details::{self as details_view, DetailsState},
    favorites::{self, FavoritesState},
    history::{self, HistoryState},
    home::{self, HomeState},
    listing::{self, ListingState},
    notifications::{self, NotificationsState},
    player as player_view,
    search::{self, SearchState},
};
use meridian_toolkit::prelude::*;
use meridian_toolkit::style::{Choices, Scheme};
use meridian_toolkit::tray::{Tray, TrayCategory, TrayEvent, TrayMenuItem, TraySpec, TrayStatus};
use movo_core::client::RezkaClient;
use movo_core::client::models::MediaItem;
use movo_core::storage::cache::ImageCache;
use movo_core::storage::settings::AppSettings;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Debug)]
pub enum PushedPage {
    Details(Box<DetailsState>),
    Listing(ListingState),
    Actor(ActorState),
}

pub struct MovoApp {
    pub(super) client: Arc<RezkaClient>,
    pub(super) settings: AppSettings,
    pub(super) sender: Sender<Message>,
    pub(super) remote: RemoteSender<Message>,
    pub(super) tray: Option<Tray>,
    pub(super) window_visible: bool,
    pub(super) window_size: (f32, f32),
    last_bottom_clearance: Cell<f32>,
    pub(super) signed_out_by_user: bool,
    pub(super) play_request_id: u64,
    pub(super) active_playbacks: usize,

    pub(super) area: Area,
    pub(super) previous_area: Area,
    pub(super) stack: Vec<PushedPage>,
    pub(super) next_page_id: u64,
    pub(super) scroll_restore_gen: u64,

    pub(super) home: HomeState,
    pub(super) catalog: CatalogState,
    pub(super) collections: CollectionsState,
    pub(super) search: SearchState,
    pub(super) favorites: FavoritesState,
    pub(super) history: HistoryState,
    pub(super) notifications: NotificationsState,

    pub(super) posters: PosterStore,
    pub(super) modal: Option<Modal>,
    pub(super) player: Option<BuiltinPlayerSession>,
    pub(super) pending_player: Rc<RefCell<Option<PlayerOpenedPayload>>>,
    pub(super) next_player_id: u64,
    pub(super) search_debounce: Option<Timer>,
}

impl MovoApp {
    pub fn new(sender: Sender<Message>) -> Self {
        Self::with_client(
            sender,
            Arc::new(RezkaClient::new()),
            AppSettings::load(),
            true,
        )
    }

    pub fn with_client(
        sender: Sender<Message>,
        client: Arc<RezkaClient>,
        settings: AppSettings,
        enable_tray: bool,
    ) -> Self {
        client.set_hidden_countries(settings.hidden_countries.clone());
        let remote = sender.remote();
        let initial_area = Area::from_setting(&settings.initial_view);
        let tray = enable_tray.then(|| Tray::new(tray_spec(0)));

        let mut app = Self {
            client,
            settings,
            sender,
            remote,
            tray,
            window_visible: true,
            window_size: (1160.0, 760.0),
            last_bottom_clearance: Cell::new(0.0),
            signed_out_by_user: false,
            play_request_id: 0,
            active_playbacks: 0,
            area: initial_area,
            previous_area: if initial_area == Area::Search {
                Area::Home
            } else {
                initial_area
            },
            stack: Vec::new(),
            next_page_id: 1,
            scroll_restore_gen: 0,
            home: HomeState::default(),
            catalog: CatalogState::default(),
            collections: CollectionsState::default(),
            search: SearchState::default(),
            favorites: FavoritesState::default(),
            history: HistoryState::default(),
            notifications: NotificationsState::default(),
            posters: PosterStore::default(),
            modal: None,
            player: None,
            pending_player: Rc::new(RefCell::new(None)),
            next_player_id: 1,
            search_debounce: None,
        };

        runtime::runtime().spawn(async {
            let _ = tokio::task::spawn_blocking(ImageCache::trim).await;
        });
        app.start_session_restore();
        app.ensure_area_loaded(initial_area);
        app
    }

    pub fn bottom_clearance(&self) -> f32 {
        self.last_bottom_clearance.get()
    }

    pub fn active_scroll_offset(&self) -> f32 {
        match self.stack.last() {
            Some(PushedPage::Details(state)) => state.scroll_offset,
            Some(PushedPage::Listing(state)) => state.paged.scroll_offset,
            Some(PushedPage::Actor(state)) => state.scroll_offset,
            None => match self.area {
                Area::Home => self.home.scroll_offset,
                Area::Catalog => self.catalog.paged.scroll_offset,
                Area::Collections => self.collections.paged.scroll_offset,
                Area::Search => self.search.paged.scroll_offset,
                Area::Favorites => self.favorites.paged.scroll_offset,
                Area::History => self.history.scroll_offset(),
                Area::Notifications => self.notifications.scroll_offset,
            },
        }
    }

    pub(super) fn is_modal_player_active(&self) -> bool {
        self.player
            .as_ref()
            .is_some_and(|session| session.mode == PlayerMode::Modal)
    }

    pub(super) fn bump_scroll_restore(&mut self) {
        self.scroll_restore_gen = self.scroll_restore_gen.wrapping_add(1).max(1);
    }

    pub(super) fn alloc_page_id(&mut self) -> u64 {
        let id = self.next_page_id;
        self.next_page_id = self.next_page_id.wrapping_add(1).max(1);
        id
    }

    pub(super) fn toast(&self, text: impl Into<String>) {
        self.sender.toast(text);
    }

    pub(super) fn notify_session_ended(&self) {
        if !self.signed_out_by_user {
            self.toast(tr!("err-session"));
        }
    }

    pub(super) fn refresh_tray(&self) {
        if let Some(tray) = &self.tray {
            tray.update(tray_spec(self.notifications.unread_count()));
        }
    }

    pub(super) fn ensure_media_posters(&mut self, items: &[MediaItem]) {
        let urls: Vec<&str> = items
            .iter()
            .filter_map(|item| item.poster_url.as_deref())
            .collect();
        self.posters.ensure(urls, &self.remote);
    }

    pub(super) fn reload_account_views(&mut self) {
        if let Some(avatar_url) = self.client.user().and_then(|user| user.avatar_url) {
            self.posters.ensure([avatar_url.as_str()], &self.remote);
        }
        self.favorites.clear();
        self.history.clear();
        self.notifications.clear();
        self.refresh_tray();
        self.load_home();
        self.load_notifications();
        self.load_search_recent();
        match self.area {
            Area::Favorites => self.load_favorites_categories(),
            Area::History => self.load_history(),
            _ => {}
        }
        if let Some(PushedPage::Details(details)) = self.stack.last() {
            let page_id = details.id;
            let url = details.url.clone();
            self.load_details(page_id, url);
        }
    }

    pub(super) fn reload_filtered_views(&mut self) {
        self.home.set_idle();
        self.catalog.paged.reset_idle();
        if !self.search.submitted_query.is_empty() {
            self.start_search(self.search.submitted_query.clone());
        }
        match self.area {
            Area::Home => self.load_home(),
            Area::Catalog => self.reload_catalog(),
            _ => {}
        }
    }

    fn page_stack(
        &self,
        narrow: bool,
        toolbar_h: f32,
        bottom_clearance: f32,
    ) -> Vec<Page<Message>> {
        let signed_in = self.client.user().is_some();
        let restore_gen = self.scroll_restore_gen;
        let root_base = match self.area {
            Area::Home => home::page(
                &self.home,
                &self.posters,
                narrow,
                toolbar_h,
                bottom_clearance,
                restore_gen,
            ),
            Area::Catalog => catalog::page(&self.catalog, &self.posters, narrow, restore_gen),
            Area::Collections => collections::page(
                &self.collections,
                &self.posters,
                narrow,
                toolbar_h,
                bottom_clearance,
                restore_gen,
            ),
            Area::Search => search::page(
                &self.search,
                &self.posters,
                narrow,
                toolbar_h,
                bottom_clearance,
                restore_gen,
            ),
            Area::Favorites => favorites::page(
                &self.favorites,
                signed_in,
                &self.posters,
                narrow,
                toolbar_h,
                bottom_clearance,
                restore_gen,
            ),
            Area::History => history::page(
                &self.history,
                signed_in,
                &self.posters,
                narrow,
                toolbar_h,
                bottom_clearance,
                restore_gen,
            ),
            Area::Notifications => notifications::page(
                &self.notifications,
                signed_in,
                toolbar_h,
                bottom_clearance,
                restore_gen,
            ),
        };
        let root = apply_root_chrome(
            root_base,
            self.area,
            self.notifications.unread_count(),
            narrow,
        )
        .key(("root", self.area));
        let mut pages = Vec::with_capacity(1 + self.stack.len());
        pages.push(root);
        for pushed in &self.stack {
            let page = match pushed {
                PushedPage::Details(state) => {
                    details_view::page(state, &self.posters, narrow, toolbar_h, restore_gen)
                }
                PushedPage::Listing(state) => {
                    listing::page(state, &self.posters, narrow, toolbar_h, restore_gen)
                }
                PushedPage::Actor(state) => {
                    actor::page(state, &self.posters, toolbar_h, restore_gen)
                }
            };
            pages.push(page);
        }
        pages
    }

    fn handle_tray_event(&mut self, event: TrayEvent) {
        match event {
            TrayEvent::Activate { activation_token }
            | TrayEvent::SecondaryActivate { activation_token } => {
                self.show_window(activation_token);
            }
            TrayEvent::MenuItem {
                id,
                activation_token,
            } => match id.as_str() {
                "open" => self.show_window(activation_token),
                "quit" => {
                    self.close_builtin_player();
                    self.sender.quit();
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn show_window(&mut self, activation_token: Option<String>) {
        self.window_visible = true;
        if let Some(token) = activation_token {
            self.sender.activate(token);
        }
    }
}

impl App for MovoApp {
    type Message = Message;

    fn choices(&self, mut session: Choices) -> Choices {
        match self.settings.theme.as_str() {
            "light" => session.scheme = Scheme::Light,
            "dark" => session.scheme = Scheme::Dark,
            _ => {}
        }
        session
    }

    fn shows(&self) -> bool {
        self.window_visible
    }

    fn subscriptions(&self, _cx: &Context) -> Vec<Subscription<Message>> {
        let mut subs = Vec::new();
        if let Some(tray) = &self.tray {
            subs.push(tray.events().map(|event| Message::Tray(Box::new(event))));
        }
        if let Some(player) = self.player.as_ref().and_then(BuiltinPlayerSession::player) {
            subs.push(
                player
                    .updates()
                    .map(|state| Message::PlayerStateUpdated(Box::new(state))),
            );
        }
        subs
    }

    fn windows(&self) -> Vec<ExtraWindow<Message>> {
        match self.player.as_ref() {
            Some(session) if session.mode == PlayerMode::Detached => {
                vec![player_view::detached_window(session, self.sender.clone())]
            }
            _ => Vec::new(),
        }
    }

    fn update(&mut self, message: Message) {
        let _ = self.update_changed(message);
    }

    fn update_changed(&mut self, message: Message) -> bool {
        match message {
            Message::WindowShow(token) => self.show_window(token),
            Message::WindowCloseRequested => {
                self.pause_attached_player_on_hide();
                self.window_visible = false;
            }
            Message::WindowGeometryChanged { width, height } => {
                self.window_size = (width, height);
                return false;
            }
            Message::Tray(event) => self.handle_tray_event(*event),
            Message::PostersLoaded => {
                return self.posters.drain_completions() && !self.is_modal_player_active();
            }
            Message::DetailsScroll { page_id, offset } => {
                if let Some(state) = self.details_mut(page_id) {
                    state.scroll_offset = offset.max(0.0);
                }
                return false;
            }
            Message::ActorScroll { page_id, offset } => {
                if let Some(PushedPage::Actor(state)) = self
                    .stack
                    .iter_mut()
                    .find(|page| matches!(page, PushedPage::Actor(actor) if actor.id == page_id))
                {
                    state.scroll_offset = offset.max(0.0);
                }
                return false;
            }
            Message::NotificationsScroll(offset) => {
                self.notifications.scroll_offset = offset.max(0.0);
                return false;
            }

            Message::SelectArea(_)
            | Message::CloseSearch
            | Message::RefreshActive
            | Message::OpenMedia(_)
            | Message::OpenPath { .. }
            | Message::OpenActor { .. }
            | Message::PopTo(_)
            | Message::HomeLoaded { .. }
            | Message::HomePageScroll(_)
            | Message::OpenHomeSection(_)
            | Message::CatalogCategory(_)
            | Message::CatalogSort(_)
            | Message::CatalogCountry(_)
            | Message::CatalogScroll(_)
            | Message::CatalogPageLoaded { .. }
            | Message::CollectionsScroll(_)
            | Message::CollectionsPageLoaded { .. }
            | Message::SearchQueryChanged(_)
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
            | Message::ApplySearchFilters
            | Message::FavoritesCategory(_)
            | Message::FavoritesScroll(_)
            | Message::FavoritesCategoriesLoaded(_)
            | Message::FavoritesPageLoaded { .. }
            | Message::HistoryLoaded(_)
            | Message::HistoryScroll(_)
            | Message::HistoryToggleWatched { .. }
            | Message::HistoryWatchedUpdated { .. }
            | Message::HistoryAskRemove { .. }
            | Message::HistoryConfirmRemove(_)
            | Message::HistoryRemoved { .. }
            | Message::NotificationsLoaded { .. }
            | Message::NotificationOpen { .. }
            | Message::ListingScroll { .. }
            | Message::ListingPageLoaded { .. }
            | Message::OpenCountryPicker(_)
            | Message::CountryPickerQuery(_)
            | Message::CountryPickerPick(_) => {
                return self.handle_browse(message) && !self.is_modal_player_active();
            }

            Message::DetailsLoaded { .. }
            | Message::DetailsSelectTranslator { .. }
            | Message::DetailsEpisodesLoaded { .. }
            | Message::DetailsToggleSeason { .. }
            | Message::DetailsPlay { .. }
            | Message::DetailsPlayPrimary(_)
            | Message::DetailsOpenTrailer(_)
            | Message::DetailsTrailerLoaded { .. }
            | Message::DetailsToggleScheduleWatched { .. }
            | Message::DetailsScheduleUpdated { .. }
            | Message::DetailsOpenFavorites(_)
            | Message::DetailsToggleFavorite { .. }
            | Message::DetailsFavoriteUpdated { .. }
            | Message::DetailsOpenComments(_)
            | Message::DetailsOpenRating(_)
            | Message::ActorLoaded { .. }
            | Message::CommentsPage(_)
            | Message::CommentsLoaded { .. }
            | Message::CommentsRevealSpoiler(_)
            | Message::CommentsLike(_)
            | Message::CommentsLiked { .. }
            | Message::RatingValue(_)
            | Message::RatingSubmit
            | Message::RatingSubmitted { .. } => {
                self.handle_details(message);
                return !self.is_modal_player_active();
            }

            Message::WatchSynced(_) => {
                self.handle_playback(message);
                return !self.is_modal_player_active();
            }
            Message::StreamLoaded { .. }
            | Message::QualityPickerSelect(_)
            | Message::QualityPickerConfirm
            | Message::AppPickerSelect(_)
            | Message::PlaybackLaunchReady(_)
            | Message::Playback(_) => self.handle_playback(message),

            Message::PlayerResumeReady { .. }
            | Message::PlayerOpened(_)
            | Message::PlayerSubtitlesLoaded { .. }
            | Message::PlayerStateUpdated(_)
            | Message::PlayerEvent(_)
            | Message::PlayerShortcut(_)
            | Message::PlayerRevealControls
            | Message::PlayerToggleControls
            | Message::PlayerHideControls(_)
            | Message::PlayerStageDoubleTap
            | Message::PlayerStageDrag(_)
            | Message::PlayerDetachedGeometry { .. }
            | Message::PlayerBrightnessSynced(_)
            | Message::PlayerHideGestureHud(_)
            | Message::PlayerSetMode(_)
            | Message::PlayerSetFullscreen(_)
            | Message::PlayerEscape
            | Message::PlayerPreviousEpisode
            | Message::PlayerNextEpisode
            | Message::PlayerRetry
            | Message::PlayerOpenExternal
            | Message::PlayerClose
            | Message::PlayerProgressSaved(_) => return self.handle_builtin_player(message),

            Message::SessionRestored(_)
            | Message::OpenSettings
            | Message::CloseModal
            | Message::OpenSignIn
            | Message::SignInUsername(_)
            | Message::SignInPassword(_)
            | Message::SubmitSignIn
            | Message::SignInFinished(_)
            | Message::RequestSignOut
            | Message::ConfirmSignOut
            | Message::SignOutFinished(_)
            | Message::SettingsSearch(_)
            | Message::SettingsTheme(_)
            | Message::SettingsInitialView(_)
            | Message::SettingsDefaultQuality(_)
            | Message::SettingsToggleAskQuality
            | Message::SettingsToggleAutoNext
            | Message::SettingsToggleSortVoices
            | Message::SettingsPlayer(_)
            | Message::SettingsCustomCommand(_)
            | Message::SettingsOpenHiddenCountries
            | Message::SettingsCloseHiddenCountries
            | Message::SettingsHiddenQuery(_)
            | Message::SettingsToggleHiddenCountry(_)
            | Message::SettingsClearHiddenCountries
            | Message::SettingsClearCache
            | Message::SettingsCacheCleared => self.handle_settings(message),
        }
        true
    }

    fn body(&self, cx: &Context) -> Body<Message> {
        if let Some(session) = self
            .player
            .as_ref()
            .filter(|session| session.mode == PlayerMode::Modal)
        {
            return Body::page(player_view::modal_page(
                session,
                cx.fullscreen(),
                self.sender.clone(),
            ))
            .window_menu(false)
            .on_close(Message::WindowCloseRequested)
            .on_window_change(|geo| Message::WindowGeometryChanged {
                width: geo.width,
                height: geo.height,
            })
            .shortcuts([player_shortcut_section()]);
        }

        let user = self.client.user();
        let narrow = cx.narrow();
        let toolbar_h = meridian_toolkit::toolbar_height(cx.style().corner_scale);
        let bottom_clearance = cx.bottom_clearance();
        self.last_bottom_clearance.set(bottom_clearance);
        let pages = self.page_stack(narrow, toolbar_h, bottom_clearance);
        let modal = self.modal.as_ref().map(|active| {
            render_modal(active, &self.settings, user.as_ref(), &self.posters).key("modal-sheet")
        });

        let prefs_item =
            MenuItem::new(tr!("preferences"), Message::OpenSettings).shortcut("<Control>comma");

        let mini_bottom_clearance = if self.stack.is_empty() {
            bottom_clearance
        } else {
            0.0
        };
        let mini_player = self
            .player
            .as_ref()
            .filter(|session| session.mode == PlayerMode::Mini)
            .map(|session| player_view::mini_overlay(session, narrow, mini_bottom_clearance));

        let escape_closes_search =
            self.area == Area::Search && self.stack.is_empty() && self.modal.is_none();

        attach_shortcuts(
            Body::pages(pages, Message::PopTo)
                .menu([[prefs_item]])
                .on_close(Message::WindowCloseRequested)
                .on_window_change(|geo| Message::WindowGeometryChanged {
                    width: geo.width,
                    height: geo.height,
                }),
        )
        .when(escape_closes_search, |body| {
            body.shortcut("Escape", Message::CloseSearch)
        })
        .when_some(mini_player, |body, mini| body.over([mini]))
        .when_some(modal, |body, sheet| body.over([sheet]))
    }
}

fn attach_shortcuts(body: Body<Message>) -> Body<Message> {
    let nav = tr!("shortcuts-navigation");
    let area_shortcuts = [
        (tr!("shortcuts-home"), "<Alt>1", Area::Home),
        (tr!("shortcuts-catalog"), "<Alt>2", Area::Catalog),
        (tr!("shortcuts-collections"), "<Alt>3", Area::Collections),
        (tr!("shortcuts-search"), "<Alt>4", Area::Search),
        (tr!("shortcuts-favorites"), "<Alt>5", Area::Favorites),
        (tr!("shortcuts-history"), "<Alt>6", Area::History),
        (
            tr!("shortcuts-notifications"),
            "<Alt>7",
            Area::Notifications,
        ),
    ];
    let body = body
        .shortcut_in(
            "General",
            tr!("shortcuts-preferences"),
            "<Control>comma",
            Message::OpenSettings,
        )
        .shortcut_in(
            &nav,
            tr!("shortcuts-refresh"),
            "<Control>r",
            Message::RefreshActive,
        )
        .shortcut_in(
            &nav,
            tr!("shortcuts-search"),
            "<Control>f",
            Message::SelectArea(Area::Search),
        );
    area_shortcuts
        .into_iter()
        .fold(body, |acc, (label, key, area)| {
            acc.shortcut_in(&nav, label, key, Message::SelectArea(area))
        })
        .shortcuts([player_shortcut_section()])
}

fn player_shortcut_section() -> ShortcutSection {
    ShortcutSection {
        title: tr!("shortcuts-player"),
        shortcuts: vec![
            (tr!("shortcuts-player-play-pause"), vec!["Space".to_owned()]),
            (
                tr!("shortcuts-player-fullscreen"),
                vec!["f".to_owned(), "F11".to_owned()],
            ),
            (tr!("shortcuts-player-mute"), vec!["m".to_owned()]),
            (tr!("shortcuts-player-seek-back"), vec!["Left".to_owned()]),
            (
                tr!("shortcuts-player-seek-forward"),
                vec!["Right".to_owned()],
            ),
            (tr!("shortcuts-player-volume-up"), vec!["Up".to_owned()]),
            (tr!("shortcuts-player-volume-down"), vec!["Down".to_owned()]),
            (tr!("shortcuts-player-close"), vec!["Escape".to_owned()]),
        ],
    }
}

fn tray_spec(unread: usize) -> TraySpec {
    let status = if unread > 0 {
        TrayStatus::NeedsAttention
    } else {
        TrayStatus::Active
    };
    TraySpec::new(crate::APP_ID, "Movo")
        .category(TrayCategory::ApplicationStatus)
        .status(status)
        .icon_name("io.github.sachesi.Movo-symbolic")
        .menu([
            TrayMenuItem::item("open", tr!("open-movo")),
            TrayMenuItem::separator(),
            TrayMenuItem::item("quit", tr!("quit")),
        ])
}
