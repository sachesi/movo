use super::{MovoApp, PushedPage};
use crate::api;
use crate::dialogs::{CommentsModal, FavoritesPickerModal, Modal, RatingModal};
use crate::i18n::tr;
use crate::message::{Area, DetailsPayload, Message};
use crate::playback::PlayRequest;
use crate::runtime::{self, Guarded, accepts, account_of};
use crate::ui::cards::CardEntry;
use crate::views::LoadState;
use crate::views::details::{DetailsLoaded, DetailsState};
use crate::views::details_logic::sort_by_voice_rating;
use movo_core::client::models::{ActorDetails, CommentsPage, MediaType, Season};
use movo_core::storage::history::WatchHistory;
use std::collections::HashSet;
use std::sync::Arc;

impl MovoApp {
    pub(super) fn handle_details(&mut self, message: Message) {
        match message {
            Message::CommentsPage(_)
            | Message::CommentsLoaded { .. }
            | Message::CommentsRevealSpoiler(_)
            | Message::CommentsLike(_)
            | Message::CommentsLiked { .. }
            | Message::RatingValue(_)
            | Message::RatingSubmit
            | Message::RatingSubmitted { .. }
            | Message::ActorLoaded { .. } => self.handle_details_modals(message),
            Message::DetailsLoaded {
                page_id,
                request_id,
                loaded,
            } => self.on_details_loaded(page_id, request_id, loaded),
            Message::DetailsSelectTranslator { page_id, index } => {
                self.on_select_translator(page_id, index);
            }
            Message::DetailsEpisodesLoaded {
                page_id,
                translator_id,
                loaded,
            } => self.on_episodes_loaded(page_id, translator_id, loaded),
            Message::DetailsToggleSeason { page_id, index } => {
                if let Some(state) = self.details_mut(page_id) {
                    state.toggle_season(index);
                }
            }
            Message::DetailsPlay {
                page_id,
                season,
                episode,
            } => self.start_details_play(page_id, season, episode),
            Message::DetailsPlayPrimary(page_id) => self.start_primary_play(page_id),
            Message::DetailsOpenTrailer(page_id) => self.fetch_trailer(page_id),
            Message::DetailsTrailerLoaded { page_id, loaded } => {
                self.on_trailer_loaded(page_id, loaded);
            }
            Message::DetailsToggleScheduleWatched { page_id, id } => {
                self.toggle_schedule_watched(page_id, id);
            }
            Message::DetailsScheduleUpdated { page_id, loaded }
            | Message::DetailsFavoriteUpdated { page_id, loaded } => {
                self.on_details_mutated(page_id, loaded);
            }
            Message::DetailsOpenFavorites(page_id) => self.open_favorites_picker(page_id),
            Message::DetailsToggleFavorite {
                page_id,
                category_id,
            } => self.toggle_favorite(page_id, category_id),
            Message::DetailsOpenComments(page_id) => self.open_comments(page_id),
            Message::DetailsOpenRating(page_id) => self.open_rating(page_id),
            _ => {}
        }
    }

    fn handle_details_modals(&mut self, message: Message) {
        match message {
            Message::ActorLoaded { page_id, loaded } => self.on_actor_loaded(page_id, loaded),
            Message::CommentsPage(page) => self.load_comments_page(page),
            Message::CommentsLoaded {
                post_id,
                page,
                loaded,
            } => self.on_comments_loaded(post_id, page, loaded),
            Message::CommentsRevealSpoiler(id) => {
                if let Some(Modal::Comments(state)) = &mut self.modal {
                    state.revealed_spoilers.insert(id);
                }
            }
            Message::CommentsLike(id) => self.like_comment(id),
            Message::CommentsLiked { comment_id, loaded } => {
                self.on_comment_liked(comment_id, loaded);
            }
            Message::RatingValue(value) => {
                if let Some(Modal::Rating(state)) = &mut self.modal {
                    state.value = value.round().clamp(1.0, 10.0);
                }
            }
            Message::RatingSubmit => self.submit_rating(),
            Message::RatingSubmitted {
                post_id,
                rating,
                loaded,
            } => self.on_rating_submitted(post_id, rating, loaded),
            _ => {}
        }
    }

    pub(super) fn details_mut(&mut self, page_id: u64) -> Option<&mut DetailsState> {
        self.stack.iter_mut().find_map(|entry| match entry {
            PushedPage::Details(state) if state.id == page_id => Some(state.as_mut()),
            _ => None,
        })
    }

    fn details_ref(&self, page_id: u64) -> Option<&DetailsState> {
        self.stack.iter().find_map(|entry| match entry {
            PushedPage::Details(state) if state.id == page_id => Some(state.as_ref()),
            _ => None,
        })
    }

    pub(super) fn load_details(&mut self, page_id: u64, url: String) {
        let Some(request_id) = self.details_mut(page_id).map(DetailsState::begin_load) else {
            return;
        };
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let user_id = client.user().map(|user| user.user_id);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { fetch_details_payload(client, url, user_id).await },
            move |loaded| Message::DetailsLoaded {
                page_id,
                request_id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_details_loaded(
        &mut self,
        page_id: u64,
        request_id: u64,
        loaded: Arc<Guarded<DetailsPayload>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        if self
            .details_ref(page_id)
            .is_none_or(|state| state.request_id != request_id)
        {
            return;
        }
        match &loaded.result {
            Ok(payload) => self.apply_details_payload(page_id, payload),
            Err(error) => {
                if let Some(state) = self.details_mut(page_id) {
                    state.data = LoadState::Error(api::describe(error));
                }
            }
        }
    }

    fn apply_details_payload(&mut self, page_id: u64, payload: &DetailsPayload) {
        let mut details = payload.details.clone();
        if self.settings.sort_voices {
            sort_by_voice_rating(&mut details);
        }
        self.queue_details_posters(&details);

        let selected_translator = payload
            .resume
            .as_ref()
            .and_then(|entry| entry.translator_id)
            .and_then(|id| details.translators.iter().position(|t| t.id == id))
            .unwrap_or(0);
        let should_fetch_episodes = details.seasons.is_empty()
            && details.media_type == MediaType::TVSeries
            && !details.translators.is_empty();
        let post_id = details.id;
        let first_translator_id = details.translators.get(selected_translator).map(|t| t.id);
        let schedules = details.schedules.clone();
        let fav_ids = details.favorite_category_ids.clone();
        let fav_cats = payload.favorite_categories.clone();

        let related_cards: Vec<CardEntry> = details
            .related
            .iter()
            .cloned()
            .map(CardEntry::new)
            .collect();
        let mut should_restore_scroll = false;
        if let Some(state) = self.details_mut(page_id) {
            state.selected_translator = selected_translator;
            state.data = LoadState::Ready(DetailsLoaded {
                details,
                related_cards,
                favorite_categories: fav_cats.clone(),
                resume: payload.resume.clone(),
                account_point: payload.account_point,
            });
            state.align_season_to_resume();
            should_restore_scroll = state.scroll_offset > 0.0;
        }
        if should_restore_scroll {
            self.bump_scroll_restore();
        }
        if let Some(Modal::FavoritesPicker(picker)) = &mut self.modal
            && picker.page_id == page_id
        {
            picker.categories = fav_cats;
            picker.active_ids = fav_ids;
        }
        if should_fetch_episodes && let Some(translator_id) = first_translator_id {
            self.request_episodes(page_id, post_id, translator_id, schedules);
        }
    }

    fn queue_details_posters(&mut self, details: &movo_core::client::models::MediaDetails) {
        let mut urls: Vec<&str> = Vec::new();
        if let Some(url) = details.poster_hq_url.as_deref() {
            urls.push(url);
        }
        if let Some(url) = details.poster_url.as_deref() {
            urls.push(url);
        }
        for item in &details.related {
            if let Some(url) = item.poster_url.as_deref() {
                urls.push(url);
            }
        }
        self.posters.ensure(urls, &self.remote);
    }

    fn on_select_translator(&mut self, page_id: u64, index: usize) {
        let fetch = self.details_mut(page_id).and_then(|state| {
            state.selected_translator = index;
            let loaded = state.loaded()?;
            let translator = loaded.details.translators.get(index)?;
            let is_series = state.is_series();
            is_series.then(|| {
                (
                    loaded.details.id,
                    translator.id,
                    loaded.details.schedules.clone(),
                )
            })
        });
        if let Some((post_id, translator_id, schedules)) = fetch {
            self.request_episodes(page_id, post_id, translator_id, schedules);
        }
    }

    fn request_episodes(
        &mut self,
        page_id: u64,
        post_id: i64,
        translator_id: i64,
        schedules: Vec<movo_core::client::models::ScheduleGroup>,
    ) {
        if let Some(state) = self.details_mut(page_id) {
            state.loading_episodes = true;
        }
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move {
                client
                    .fetch_episodes(post_id, translator_id, &schedules)
                    .await
            },
            move |loaded| Message::DetailsEpisodesLoaded {
                page_id,
                translator_id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_episodes_loaded(
        &mut self,
        page_id: u64,
        translator_id: i64,
        loaded: Arc<Guarded<Vec<Season>>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        let Some(state) = self.details_mut(page_id) else {
            return;
        };
        if state.current_translator().map(|t| t.id) != Some(translator_id) {
            return;
        }
        state.loading_episodes = false;
        match &loaded.result {
            Ok(seasons) => {
                if let Some(data) = state.loaded_mut() {
                    data.details.seasons = seasons.clone();
                }
                state.align_season_to_resume();
            }
            Err(error) => self.toast(api::describe(error)),
        }
    }

    fn start_primary_play(&mut self, page_id: u64) {
        let target = self.details_ref(page_id).and_then(|state| {
            if state.is_series() {
                state
                    .primary_series_target()
                    .map(|(season, ep)| (Some(season), Some(ep)))
            } else {
                Some((None, None))
            }
        });
        if let Some((season, episode)) = target {
            self.start_details_play(page_id, season, episode);
        }
    }

    fn start_details_play(&mut self, page_id: u64, season: Option<i64>, episode: Option<i64>) {
        let request = self.details_ref(page_id).and_then(|state| {
            let loaded = state.loaded()?;
            let translator = state.current_translator()?;
            Some(PlayRequest {
                details: loaded.details.clone(),
                translator_id: translator.id,
                season,
                episode,
            })
        });
        if let Some(request) = request {
            self.begin_play(request);
        }
    }

    fn fetch_trailer(&self, page_id: u64) {
        let Some(post_id) = self
            .details_ref(page_id)
            .and_then(|state| state.loaded().map(|loaded| loaded.details.id))
        else {
            return;
        };
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.fetch_trailer(post_id).await },
            move |loaded| Message::DetailsTrailerLoaded {
                page_id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_trailer_loaded(&mut self, _page_id: u64, loaded: Arc<Guarded<Option<String>>>) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        match &loaded.result {
            Ok(Some(url)) if crate::playback::mpv::valid_media_url(url) => {
                self.sender.open(url.clone());
            }
            Ok(_) => self.toast(tr!("details-no-trailer")),
            Err(error) => self.toast(api::describe(error)),
        }
    }

    fn toggle_schedule_watched(&self, page_id: u64, id: String) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.toggle_schedule_watched(&id).await },
            move |loaded| Message::DetailsScheduleUpdated {
                page_id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn open_favorites_picker(&mut self, page_id: u64) {
        if self.client.user().is_none() {
            self.toast(tr!("details-sign-in-favorites"));
            return;
        }
        let Some(loaded) = self.details_ref(page_id).and_then(DetailsState::loaded) else {
            return;
        };
        self.modal = Some(Modal::FavoritesPicker(FavoritesPickerModal {
            page_id,
            categories: loaded.favorite_categories.clone(),
            active_ids: loaded.details.favorite_category_ids.clone(),
        }));
    }

    fn toggle_favorite(&self, page_id: u64, category_id: i64) {
        let Some(loaded) = self.details_ref(page_id).and_then(DetailsState::loaded) else {
            return;
        };
        let url = loaded.details.url.clone();
        let post_id = loaded.details.id;
        let favorite = !loaded.details.favorite_category_ids.contains(&category_id);
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move {
                client
                    .set_favorite(&url, post_id, category_id, favorite)
                    .await
            },
            move |loaded| Message::DetailsFavoriteUpdated {
                page_id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_details_mutated(&mut self, page_id: u64, loaded: Arc<Guarded<()>>) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        match &loaded.result {
            Ok(()) => {
                if let Some(url) = self.details_ref(page_id).map(|state| state.url.clone()) {
                    self.load_details(page_id, url);
                }
                if self.area == Area::Favorites {
                    self.load_favorites_categories();
                } else {
                    self.favorites.categories.clear();
                }
            }
            Err(error) => self.toast(api::describe(error)),
        }
    }

    fn open_comments(&mut self, page_id: u64) {
        let Some(post_id) = self
            .details_ref(page_id)
            .and_then(|state| state.loaded().map(|loaded| loaded.details.id))
        else {
            return;
        };
        self.modal = Some(Modal::Comments(CommentsModal {
            post_id,
            page: 1,
            total_pages: 1,
            data: LoadState::Loading,
            revealed_spoilers: HashSet::new(),
        }));
        self.load_comments_page(1);
    }

    fn load_comments_page(&mut self, page: usize) {
        let Some(Modal::Comments(state)) = &mut self.modal else {
            return;
        };
        let post_id = state.post_id;
        state.page = page.max(1);
        state.data = LoadState::Loading;
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.fetch_comments(post_id, page).await },
            move |loaded| Message::CommentsLoaded {
                post_id,
                page,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_comments_loaded(
        &mut self,
        post_id: i64,
        page: usize,
        loaded: Arc<Guarded<CommentsPage>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.toast(tr!("comments-account-changed-load"));
            return;
        }
        let Some(Modal::Comments(state)) = &mut self.modal else {
            return;
        };
        if state.post_id != post_id || state.page != page {
            return;
        }
        match &loaded.result {
            Ok(comments) => {
                state.page = comments.page;
                state.total_pages = comments.total_pages.max(1);
                state.data = LoadState::Ready(comments.clone());
            }
            Err(error) => {
                state.data = LoadState::Error(api::describe(error));
            }
        }
    }

    fn like_comment(&self, comment_id: String) {
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let target = comment_id.clone();
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.like_comment(&target).await },
            move |loaded| Message::CommentsLiked {
                comment_id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_comment_liked(&mut self, comment_id: String, loaded: Arc<Guarded<()>>) {
        if !accepts(&self.client, &loaded.account) {
            self.toast(tr!("comments-account-changed-like"));
            return;
        }
        match &loaded.result {
            Ok(()) => {
                if let Some(Modal::Comments(state)) = &mut self.modal
                    && let LoadState::Ready(page) = &mut state.data
                    && let Some(comment) = page.items.iter_mut().find(|c| c.id == comment_id)
                {
                    if comment.is_liked {
                        comment.likes = comment.likes.saturating_sub(1);
                    } else {
                        comment.likes = comment.likes.saturating_add(1);
                    }
                    comment.is_liked = !comment.is_liked;
                }
            }
            Err(error) => self.toast(api::describe(error)),
        }
    }

    fn open_rating(&mut self, page_id: u64) {
        if self.client.user().is_none() {
            self.toast(tr!("details-sign-in-rate"));
            return;
        }
        let Some(post_id) = self
            .details_ref(page_id)
            .and_then(|state| state.loaded().map(|loaded| loaded.details.id))
        else {
            return;
        };
        self.modal = Some(Modal::Rating(RatingModal {
            post_id,
            value: 8.0,
            busy: false,
        }));
    }

    fn submit_rating(&mut self) {
        let Some(Modal::Rating(state)) = &mut self.modal else {
            return;
        };
        if state.busy {
            return;
        }
        state.busy = true;
        let post_id = state.post_id;
        let rating = state.value.round().clamp(1.0, 10.0) as u8;
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.post_rating(post_id, rating).await },
            move |loaded| Message::RatingSubmitted {
                post_id,
                rating,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_rating_submitted(&mut self, post_id: i64, rating: u8, loaded: Arc<Guarded<()>>) {
        if matches!(&self.modal, Some(Modal::Rating(state)) if state.post_id == post_id) {
            self.modal = None;
        }
        if !accepts(&self.client, &loaded.account) {
            self.toast(tr!("rating-account-changed"));
            return;
        }
        match &loaded.result {
            Ok(()) => {
                self.toast(tr!("details-rated-toast", rating = rating));
                for page in &mut self.stack {
                    if let PushedPage::Details(state) = page
                        && let Some(data) = state.loaded_mut()
                        && data.details.id == post_id
                    {
                        data.details.has_posted_rating = true;
                    }
                }
            }
            Err(error) => self.toast(api::describe(error)),
        }
    }

    pub(super) fn load_actor(&mut self, page_id: u64, url: String) {
        for entry in &mut self.stack {
            if let PushedPage::Actor(state) = entry
                && state.id == page_id
            {
                state.data = LoadState::Loading;
            }
        }
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move { client.fetch_actor(&url).await },
            move |loaded| Message::ActorLoaded {
                page_id,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_actor_loaded(&mut self, page_id: u64, loaded: Arc<Guarded<ActorDetails>>) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        let photo_url = loaded
            .result
            .as_ref()
            .ok()
            .and_then(|actor| actor.photo_url.clone());
        if let Some(url) = photo_url {
            self.posters.ensure([url.as_str()], &self.remote);
        }
        for entry in &mut self.stack {
            if let PushedPage::Actor(state) = entry
                && state.id == page_id
            {
                state.data = match &loaded.result {
                    Ok(actor) => LoadState::Ready(actor.clone()),
                    Err(error) => LoadState::Error(api::describe(error)),
                };
            }
        }
    }
}

async fn fetch_details_payload(
    client: Arc<movo_core::client::RezkaClient>,
    url: String,
    user_id: Option<String>,
) -> Result<DetailsPayload, movo_core::error::ClientError> {
    let details = client.fetch_details(&url).await?;
    let Some(user_id) = user_id else {
        return Ok(DetailsPayload {
            details,
            favorite_categories: Vec::new(),
            resume: None,
            account_point: None,
        });
    };
    let favorite_categories = client
        .fetch_favorites_categories()
        .await
        .unwrap_or_default();
    let media_id = details.id;
    let resume = tokio::task::spawn_blocking(move || {
        WatchHistory::load(&user_id).map(|history| history.latest_for(media_id).cloned())
    })
    .await
    .map_err(|_| {
        movo_core::error::ClientError::new(
            movo_core::error::ErrorKind::Other,
            tr!("play-history-stopped"),
        )
    })?
    .map_err(movo_core::error::ClientError::from)?;
    let is_series = details.media_type == MediaType::TVSeries || !details.seasons.is_empty();
    let account_point = if resume.is_none() && is_series {
        client
            .fetch_history()
            .await
            .unwrap_or_default()
            .iter()
            .find(|row| row.media_id() == Some(media_id))
            .and_then(|row| row.position())
    } else {
        None
    };
    Ok(DetailsPayload {
        details,
        favorite_categories,
        resume,
        account_point,
    })
}
