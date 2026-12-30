use crate::error::{AuthError, PlaybackError};
use crate::playback::builtin::PlayerMode;
use crate::playback::{PlayRequest, PlaybackEvent};
use crate::runtime::Guarded;
use meridian_toolkit::video::{VideoEvent, VideoState};
use meridian_toolkit::{Drag, ScrollBounds, Secret, tray::TrayEvent};
use movo_core::client::SyncedHistory;
use movo_core::client::models::{
    AccountData, ActorDetails, CatalogCategory, Collection, CommentsPage, FavoritesCollection,
    HomeSection, MediaDetails, MediaItem, SearchFilter, Season, ServerHistoryEntry, StreamBundle,
    UserProfile,
};
use movo_core::storage::history::WatchHistoryEntry;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Area {
    Home,
    Catalog,
    Collections,
    Search,
    Favorites,
    History,
    Notifications,
}

impl Area {
    pub const ALL: [Self; 7] = [
        Self::Home,
        Self::Catalog,
        Self::Collections,
        Self::Search,
        Self::Favorites,
        Self::History,
        Self::Notifications,
    ];

    pub fn from_setting(name: &str) -> Self {
        match name {
            "catalog" => Self::Catalog,
            "collections" => Self::Collections,
            "search" => Self::Search,
            "favorites" => Self::Favorites,
            "history" => Self::History,
            "notifications" => Self::Notifications,
            _ => Self::Home,
        }
    }

    pub fn as_setting(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Catalog => "catalog",
            Self::Collections => "collections",
            Self::Search => "search",
            Self::Favorites => "favorites",
            Self::History => "history",
            Self::Notifications => "notifications",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountryPickerTarget {
    Catalog,
    Search,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerShortcut {
    SeekBack,
    SeekForward,
    VolumeUp,
    VolumeDown,
}

#[derive(Debug, Clone)]
pub struct LaunchReadyPayload {
    pub request: Arc<PlayRequest>,
    pub account: crate::runtime::Account,
    pub result: Result<LaunchOutcome, PlaybackError>,
}

#[derive(Debug, Clone)]
pub enum Message {
    WindowShow(Option<String>),
    WindowCloseRequested,
    WindowGeometryChanged {
        width: f32,
        height: f32,
    },
    Tray(Box<TrayEvent>),

    SelectArea(Area),
    CloseSearch,
    RefreshActive,
    OpenMedia(Arc<MediaItem>),
    OpenPath {
        title: String,
        path: String,
    },
    OpenActor {
        name: String,
        url: String,
    },
    PopTo(usize),

    SessionRestored(Result<Option<String>, AuthError>),
    OpenSettings,
    CloseModal,
    OpenSignIn,
    SignInUsername(String),
    SignInPassword(Secret),
    SubmitSignIn,
    SignInFinished(Result<Arc<UserProfile>, AuthError>),
    RequestSignOut,
    ConfirmSignOut,
    SignOutFinished(Result<bool, AuthError>),

    PostersLoaded,

    HomeLoaded {
        request_id: u64,
        sections: Arc<Guarded<Vec<HomeSection>>>,
        continue_watching: Arc<Guarded<Vec<ServerHistoryEntry>>>,
    },
    HomePageScroll(ScrollBounds),
    OpenHomeSection(String),

    CatalogCategory(CatalogCategory),
    CatalogSort(&'static str),
    CatalogCountry(Option<String>),
    CatalogScroll(ScrollBounds),
    CatalogPageLoaded {
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    },

    CollectionsScroll(ScrollBounds),
    CollectionsPageLoaded {
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<Collection>>>,
    },

    SearchQueryChanged(String),
    SearchDebounceFired {
        query_id: u64,
        query: String,
    },
    SearchSubmit,
    SearchPickQuery(String),
    SearchClearRecent,
    SearchRecentLoaded(Arc<Guarded<Vec<String>>>),
    SearchRecentCleared(Arc<Guarded<()>>),
    SearchSuggestionsLoaded {
        query_id: u64,
        loaded: Arc<Guarded<Vec<String>>>,
    },
    SearchScroll(ScrollBounds),
    SearchPageLoaded {
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    },
    OpenSearchFilters,
    SearchFiltersLoaded(Arc<Guarded<Vec<SearchFilter>>>),
    SearchFilterCategory(usize),
    SearchFilterGenre(usize),
    SearchFilterYear(usize),
    ApplySearchFilters,

    FavoritesCategory(usize),
    FavoritesScroll(ScrollBounds),
    FavoritesCategoriesLoaded(Arc<Guarded<Vec<FavoritesCollection>>>),
    FavoritesPageLoaded {
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    },

    HistoryLoaded(Arc<Guarded<SyncedHistory>>),
    HistoryScroll(ScrollBounds),
    HistoryToggleWatched {
        id: String,
        watched: bool,
    },
    HistoryWatchedUpdated {
        id: String,
        watched: bool,
        loaded: Arc<Guarded<()>>,
    },
    HistoryAskRemove {
        id: String,
        title: String,
    },
    HistoryConfirmRemove(String),
    HistoryRemoved {
        id: String,
        loaded: Arc<Guarded<()>>,
    },

    NotificationsLoaded {
        seen: Arc<movo_core::storage::seen_notifications::SeenNotifications>,
        loaded: Arc<Guarded<AccountData>>,
    },
    NotificationOpen {
        title: String,
        url: String,
    },
    NotificationsScroll(f32),

    ListingScroll {
        page_id: u64,
        bounds: ScrollBounds,
    },
    ListingPageLoaded {
        page_id: u64,
        request_id: u64,
        page: usize,
        loaded: Arc<Guarded<Vec<MediaItem>>>,
    },

    DetailsLoaded {
        page_id: u64,
        request_id: u64,
        loaded: Arc<Guarded<DetailsPayload>>,
    },
    DetailsSelectTranslator {
        page_id: u64,
        index: usize,
    },
    DetailsEpisodesLoaded {
        page_id: u64,
        translator_id: i64,
        loaded: Arc<Guarded<Vec<Season>>>,
    },
    DetailsToggleSeason {
        page_id: u64,
        index: usize,
    },
    DetailsPlay {
        page_id: u64,
        season: Option<i64>,
        episode: Option<i64>,
    },
    DetailsPlayPrimary(u64),
    DetailsOpenTrailer(u64),
    DetailsTrailerLoaded {
        page_id: u64,
        loaded: Arc<Guarded<Option<String>>>,
    },
    DetailsToggleScheduleWatched {
        page_id: u64,
        id: String,
    },
    DetailsScheduleUpdated {
        page_id: u64,
        loaded: Arc<Guarded<()>>,
    },
    DetailsOpenFavorites(u64),
    DetailsToggleFavorite {
        page_id: u64,
        category_id: i64,
    },
    DetailsFavoriteUpdated {
        page_id: u64,
        loaded: Arc<Guarded<()>>,
    },
    DetailsOpenComments(u64),
    DetailsOpenRating(u64),
    DetailsScroll {
        page_id: u64,
        offset: f32,
    },

    ActorLoaded {
        page_id: u64,
        loaded: Arc<Guarded<ActorDetails>>,
    },
    ActorScroll {
        page_id: u64,
        offset: f32,
    },

    CommentsPage(usize),
    CommentsLoaded {
        post_id: i64,
        page: usize,
        loaded: Arc<Guarded<CommentsPage>>,
    },
    CommentsRevealSpoiler(String),
    CommentsLike(String),
    CommentsLiked {
        comment_id: String,
        loaded: Arc<Guarded<()>>,
    },

    RatingValue(f64),
    RatingSubmit,
    RatingSubmitted {
        post_id: i64,
        rating: u8,
        loaded: Arc<Guarded<()>>,
    },

    StreamLoaded {
        request_id: u64,
        request: Arc<PlayRequest>,
        loaded: Arc<Guarded<StreamBundle>>,
    },
    QualityPickerSelect(usize),
    QualityPickerConfirm,
    AppPickerSelect(String),
    PlaybackLaunchReady(Box<LaunchReadyPayload>),
    WatchSynced(Arc<Guarded<()>>),
    Playback(Box<PlaybackEvent>),
    PlayerResumeReady {
        session_id: u64,
        start_secs: f64,
        duration_secs: f64,
    },
    PlayerOpened(u64),
    PlayerSubtitlesLoaded {
        session_id: u64,
        default_index: Option<usize>,
    },
    PlayerStateUpdated(Box<VideoState>),
    PlayerEvent(VideoEvent),
    PlayerShortcut(PlayerShortcut),
    PlayerRevealControls,
    PlayerToggleControls,
    PlayerHideControls(u64),
    PlayerStageDoubleTap,
    PlayerStageDrag(Box<Drag>),
    PlayerDetachedGeometry {
        width: f32,
        height: f32,
    },
    PlayerBrightnessSynced(Option<f32>),
    PlayerHideGestureHud(u64),
    PlayerSetMode(PlayerMode),
    PlayerSetFullscreen(bool),
    PlayerEscape,
    PlayerPreviousEpisode,
    PlayerNextEpisode,
    PlayerRetry,
    PlayerOpenExternal,
    PlayerClose,
    PlayerProgressSaved(crate::runtime::Account),

    OpenCountryPicker(CountryPickerTarget),
    CountryPickerQuery(String),
    CountryPickerPick(Option<String>),

    SettingsSearch(String),
    SettingsTheme(usize),
    SettingsInitialView(usize),
    SettingsDefaultQuality(usize),
    SettingsToggleAskQuality,
    SettingsToggleAutoNext,
    SettingsToggleSortVoices,
    SettingsPlayer(usize),
    SettingsCustomCommand(String),
    SettingsOpenHiddenCountries,
    SettingsCloseHiddenCountries,
    SettingsHiddenQuery(String),
    SettingsToggleHiddenCountry(String),
    SettingsClearHiddenCountries,
    SettingsClearCache,
    SettingsCacheCleared,
}

#[derive(Debug)]
pub struct DetailsPayload {
    pub details: MediaDetails,
    pub favorite_categories: Vec<FavoritesCollection>,
    pub resume: Option<WatchHistoryEntry>,
    pub account_point: Option<(i64, i64)>,
}

#[derive(Debug, Clone)]
pub enum LaunchOutcome {
    Tracked,
    Untracked(String),
    OpenSystem(String),
    ChooseApp(String),
}
