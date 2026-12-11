pub mod settings;
pub mod sheets;

use crate::message::{CountryPickerTarget, Message};
use crate::playback::PlayRequest;
use crate::playback::apps::VideoApp;
use crate::posters::PosterStore;
use crate::runtime::Account;
use crate::views::LoadState;
use meridian_toolkit::prelude::*;
use movo_core::client::models::{
    CommentsPage, FavoritesCollection, SearchFilter, StreamBundle, UserProfile,
};
use movo_core::storage::settings::AppSettings;
use std::collections::HashSet;
use std::sync::Arc;

#[derive(Debug)]
pub enum Modal {
    Settings(SettingsModal),
    SignIn(SignInModal),
    SignOutConfirm,
    SessionOnlyNotice,
    Comments(CommentsModal),
    Rating(RatingModal),
    FavoritesPicker(FavoritesPickerModal),
    QualityPicker(QualityPickerModal),
    AppPicker(AppPickerModal),
    CountryPicker(CountryPickerModal),
    SearchFilters(SearchFiltersModal),
    RemoveHistoryConfirm { id: String, title: String },
}

#[derive(Debug, Default)]
pub struct SettingsModal {
    pub search: String,
    pub hidden_countries_open: bool,
    pub hidden_query: String,
    pub cache_cleared: bool,
    pub player_custom_mode: bool,
}

#[derive(Debug, Default)]
pub struct SignInModal {
    pub username: String,
    pub password: Secret,
    pub busy: bool,
    pub error: Option<String>,
    pub return_to_settings: bool,
}

#[derive(Debug)]
pub struct CommentsModal {
    pub post_id: i64,
    pub page: usize,
    pub total_pages: usize,
    pub data: LoadState<CommentsPage>,
    pub revealed_spoilers: HashSet<String>,
}

#[derive(Debug)]
pub struct RatingModal {
    pub post_id: i64,
    pub value: f64,
    pub busy: bool,
}

#[derive(Debug)]
pub struct FavoritesPickerModal {
    pub page_id: u64,
    pub categories: Vec<FavoritesCollection>,
    pub active_ids: Vec<i64>,
}

#[derive(Debug)]
pub struct QualityPickerModal {
    pub request: Arc<PlayRequest>,
    pub bundle: Arc<StreamBundle>,
    pub account: Account,
    pub selected: usize,
}

#[derive(Debug)]
pub struct AppPickerModal {
    pub request: Arc<PlayRequest>,
    pub account: Account,
    pub stream_url: String,
    pub apps: Vec<VideoApp>,
}

#[derive(Debug)]
pub struct CountryPickerModal {
    pub target: CountryPickerTarget,
    pub query: String,
    pub selected: Option<String>,
}

#[derive(Debug)]
pub struct SearchFiltersModal {
    pub data: LoadState<Vec<SearchFilter>>,
    pub category_idx: usize,
    pub genre_idx: usize,
    pub year_idx: usize,
}

pub fn render_modal(
    modal: &Modal,
    settings_data: &AppSettings,
    user: Option<&UserProfile>,
    posters: &PosterStore,
) -> View<Message> {
    match modal {
        Modal::Settings(state) => settings::dialog(state, settings_data, user, posters),
        Modal::SignIn(state) => sheets::sign_in(state),
        Modal::SignOutConfirm => sheets::sign_out_confirm(),
        Modal::SessionOnlyNotice => sheets::session_only_notice(),
        Modal::Comments(state) => sheets::comments(state),
        Modal::Rating(state) => sheets::rating(state),
        Modal::FavoritesPicker(state) => sheets::favorites_picker(state),
        Modal::QualityPicker(state) => sheets::quality_picker(state),
        Modal::AppPicker(state) => sheets::app_picker(state),
        Modal::CountryPicker(state) => sheets::country_picker(state),
        Modal::SearchFilters(state) => sheets::search_filters(state),
        Modal::RemoveHistoryConfirm { id, title } => sheets::remove_history_confirm(id, title),
    }
}
