use super::{MovoApp, PushedPage};
use crate::api;
use crate::dialogs::{AppPickerModal, Modal, QualityPickerModal};
use crate::error::PlaybackError;
use crate::i18n::tr;
use crate::message::{Area, LaunchOutcome, LaunchReadyPayload, Message};
use crate::playback::apps::video_applications;
use crate::playback::mpv::{
    HistorySeed, LaunchRequest, monitor, runtime_socket_path, spawn_custom, spawn_mpv,
    spawn_mpv_untracked, spawn_vlc, valid_media_url,
};
use crate::playback::{
    PlayRequest, PlaybackEvent, PlayerKind, default_stream_index, default_subtitle,
    next_episode_request, player_kind, stream_title,
};
use crate::runtime::{self, Account, Guarded, accepts, account_of};
use movo_core::client::models::StreamBundle;
use movo_core::storage::history::WatchHistory;
use std::sync::Arc;

impl MovoApp {
    pub(super) fn handle_playback(&mut self, message: Message) {
        match message {
            Message::StreamLoaded {
                request_id,
                request,
                loaded,
            } => self.on_stream_loaded(request_id, request, loaded),
            Message::QualityPickerSelect(index) => {
                if let Some(Modal::QualityPicker(picker)) = &mut self.modal {
                    picker.selected = index;
                }
            }
            Message::QualityPickerConfirm => self.confirm_quality_picker(),
            Message::AppPickerSelect(app_id) => self.confirm_app_picker(app_id),
            Message::PlaybackLaunchReady(payload) => {
                self.on_launch_ready(payload.request, payload.account, payload.result);
            }
            Message::WatchSynced(loaded) => self.on_watch_synced(loaded),
            Message::Playback(event) => self.on_playback_event(*event),
            _ => {}
        }
    }

    pub(super) fn begin_play(&mut self, request: PlayRequest) {
        if self.client.user().is_none() {
            self.toast(tr!("play-sign-in"));
            return;
        }
        self.play_request_id = self.play_request_id.wrapping_add(1);
        let request_id = self.play_request_id;
        let client = Arc::clone(&self.client);
        let account = account_of(&client);
        let details = request.details.clone();
        let translator_id = request.translator_id;
        let season = request.season;
        let episode = request.episode;
        let request = Arc::new(request);
        let request_for_msg = Arc::clone(&request);

        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            account,
            move |client| async move {
                match (season, episode) {
                    (Some(season), Some(episode)) => {
                        client
                            .fetch_episode_stream(details.id, translator_id, season, episode)
                            .await
                    }
                    _ => match details.translators.iter().find(|t| t.id == translator_id) {
                        Some(translator) => client.fetch_movie_stream(details.id, translator).await,
                        None => Err(tr!("play-voice-missing", id = translator_id).into()),
                    },
                }
            },
            move |loaded| Message::StreamLoaded {
                request_id,
                request: request_for_msg,
                loaded: Arc::new(loaded),
            },
        );
    }

    fn on_stream_loaded(
        &mut self,
        request_id: u64,
        request: Arc<PlayRequest>,
        loaded: Arc<Guarded<StreamBundle>>,
    ) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        if request_id != self.play_request_id {
            return;
        }
        match &loaded.result {
            Ok(bundle) if bundle.streams.is_empty() => {
                self.toast(tr!("play-no-streams"));
            }
            Ok(bundle) => {
                let Some(account) = loaded.account.clone() else {
                    self.notify_session_ended();
                    return;
                };
                let default_idx = default_stream_index(bundle, &self.settings.default_quality);
                let bundle = Arc::new(bundle.clone());
                if self.settings.ask_quality_before_play && bundle.streams.len() > 1 {
                    self.modal = Some(Modal::QualityPicker(QualityPickerModal {
                        request,
                        bundle,
                        account,
                        selected: default_idx,
                    }));
                } else {
                    self.launch_stream(request, bundle, default_idx, account);
                }
            }
            Err(error) => self.toast(api::describe(error)),
        }
    }

    fn confirm_quality_picker(&mut self) {
        let Some(Modal::QualityPicker(picker)) = self.modal.take() else {
            return;
        };
        self.launch_stream(
            picker.request,
            picker.bundle,
            picker.selected,
            picker.account,
        );
    }

    fn launch_stream(
        &mut self,
        request: Arc<PlayRequest>,
        bundle: Arc<StreamBundle>,
        index: usize,
        account: Account,
    ) {
        let command = self.settings.external_player.trim().to_owned();
        if player_kind(&command) == PlayerKind::BuiltIn {
            self.open_builtin_player(request, bundle, index, account);
            return;
        }
        self.close_builtin_player();
        self.launch_external_stream(request, bundle, index, account, command);
    }

    pub(super) fn launch_external_stream(
        &mut self,
        request: Arc<PlayRequest>,
        bundle: Arc<StreamBundle>,
        index: usize,
        account: Account,
        command: String,
    ) {
        let Some(url) = bundle
            .streams
            .get(index)
            .and_then(|stream| stream.best_url())
            .filter(|url| valid_media_url(url))
            .map(str::to_owned)
        else {
            self.toast(tr!("play-no-url"));
            return;
        };

        let remote = self.remote.clone();
        let monitor_remote = self.remote.clone();
        let request_clone = Arc::clone(&request);
        let account_clone = account.clone();

        runtime::spawn_async(
            remote,
            async move {
                let launch_req =
                    build_launch_request(&request_clone, &bundle, url, &account_clone).await;
                let outcome = match launch_req {
                    Ok(req) => run_player(command, req, monitor_remote).await,
                    Err(error) => Err(error),
                };
                (request_clone, account_clone, outcome)
            },
            |(request, account, result)| {
                Message::PlaybackLaunchReady(Box::new(LaunchReadyPayload {
                    request,
                    account,
                    result,
                }))
            },
        );
    }

    fn on_launch_ready(
        &mut self,
        request: Arc<PlayRequest>,
        account: Account,
        result: Result<LaunchOutcome, PlaybackError>,
    ) {
        match result {
            Ok(LaunchOutcome::Tracked) => {
                self.active_playbacks += 1;
                self.sync_watch(request, account);
            }
            Ok(LaunchOutcome::Untracked(notice)) => {
                self.toast(notice);
                self.sync_watch(request, account);
            }
            Ok(LaunchOutcome::OpenSystem(url)) => {
                self.sender.open(url);
                self.toast(tr!("play-system-untracked"));
                self.sync_watch(request, account);
            }
            Ok(LaunchOutcome::ChooseApp(stream_url)) => {
                let apps = video_applications(&stream_url);
                self.modal = Some(Modal::AppPicker(AppPickerModal {
                    request,
                    account,
                    stream_url,
                    apps,
                }));
            }
            Err(error) => self.toast(error.to_string()),
        }
    }

    fn confirm_app_picker(&mut self, app_id: String) {
        let Some(Modal::AppPicker(picker)) = self.modal.take() else {
            return;
        };
        self.sender.open_in(app_id, picker.stream_url);
        self.toast(tr!("play-custom-untracked"));
        self.sync_watch(picker.request, picker.account);
    }

    pub(super) fn sync_watch(&self, request: Arc<PlayRequest>, account: Account) {
        let expected = Some(account);
        if !accepts(&self.client, &expected) {
            self.notify_session_ended();
            return;
        }
        let client = Arc::clone(&self.client);
        let (id, translator, season, episode) = (
            request.details.id,
            request.translator_id,
            request.season,
            request.episode,
        );
        runtime::spawn_guarded(
            self.remote.clone(),
            client,
            expected,
            move |client| async move { client.save_watch(id, translator, season, episode).await },
            |loaded| Message::WatchSynced(Arc::new(loaded)),
        );
    }

    fn on_watch_synced(&mut self, loaded: Arc<Guarded<()>>) {
        if !accepts(&self.client, &loaded.account) {
            self.notify_session_ended();
            return;
        }
        match &loaded.result {
            Ok(()) => self.refresh_history_after_playback(),
            Err(error) => self.toast(api::describe(error)),
        }
    }

    fn on_playback_event(&mut self, event: PlaybackEvent) {
        self.active_playbacks = self.active_playbacks.saturating_sub(1);
        match event {
            PlaybackEvent::Ended(history) => {
                self.refresh_history_after_playback();
                if self.settings.auto_next_episode
                    && accepts(&self.client, &Some(history.account.clone()))
                    && let Some(next) = next_episode_request(&history.into_request())
                {
                    self.begin_play(next);
                }
            }
            PlaybackEvent::Closed(_) => {
                self.refresh_history_after_playback();
            }
            PlaybackEvent::TrackingLost(_, message) | PlaybackEvent::Failed(_, message) => {
                self.refresh_history_after_playback();
                self.toast(message);
            }
        }
    }

    pub(super) fn refresh_history_after_playback(&mut self) {
        if self.area == Area::History {
            self.load_history();
        } else {
            self.history.clear();
        }
        if let Some(PushedPage::Details(details)) = self.stack.last() {
            let (id, url) = (details.id, details.url.clone());
            self.load_details(id, url);
        }
    }
}

async fn build_launch_request(
    request: &PlayRequest,
    bundle: &StreamBundle,
    url: String,
    account: &Account,
) -> Result<LaunchRequest, PlaybackError> {
    let user_id = account.user_id.clone();
    let media_id = request.details.id;
    let season = request.season;
    let episode = request.episode;
    let saved = tokio::task::spawn_blocking(move || {
        WatchHistory::load(&user_id)
            .map(|history| history.get_entry(media_id, season, episode).cloned())
    })
    .await
    .map_err(|_| PlaybackError::HistoryStopped)??;

    let (start_secs, duration_secs) = match saved {
        Some(entry) if !entry.is_finished() => (entry.position_secs, entry.duration_secs),
        _ => (0.0, 0.0),
    };

    Ok(LaunchRequest {
        url,
        subtitle: default_subtitle(bundle),
        title: stream_title(request),
        user_agent: bundle.user_agent.clone(),
        referer: bundle.referer.clone(),
        start_secs,
        duration_secs,
        history: HistorySeed::from_request(request, account.clone()),
    })
}

async fn run_player(
    command: String,
    request: LaunchRequest,
    remote: meridian_toolkit::RemoteSender<Message>,
) -> Result<LaunchOutcome, PlaybackError> {
    match player_kind(&command) {
        PlayerKind::BuiltIn | PlayerKind::Default => Ok(LaunchOutcome::OpenSystem(request.url)),
        PlayerKind::Ask => Ok(LaunchOutcome::ChooseApp(request.url)),
        PlayerKind::Mpv => run_mpv(command, request, remote).await,
        PlayerKind::Vlc => {
            spawn_checked(&command, PlaybackError::VlcStopped, move |cmd| {
                spawn_vlc(cmd, &request)
            })
            .await?;
            Ok(LaunchOutcome::Untracked(tr!("play-vlc-untracked")))
        }
        PlayerKind::Other => {
            let url = request.url;
            spawn_checked(&command, PlaybackError::CustomStopped, move |cmd| {
                spawn_custom(cmd, &url)
            })
            .await?;
            Ok(LaunchOutcome::Untracked(tr!("play-custom-untracked")))
        }
    }
}

async fn run_mpv(
    command: String,
    request: LaunchRequest,
    remote: meridian_toolkit::RemoteSender<Message>,
) -> Result<LaunchOutcome, PlaybackError> {
    if let Some(socket) = runtime_socket_path() {
        let req = request.clone();
        let sock = socket.clone();
        spawn_checked(&command, PlaybackError::MpvStopped, move |cmd| {
            spawn_mpv(cmd, &req, &sock)
        })
        .await?;
        tokio::spawn(monitor(
            socket,
            request.history,
            request.start_secs,
            request.duration_secs,
            move |event| {
                let _ = remote.send(Message::Playback(Box::new(event)));
            },
        ));
        return Ok(LaunchOutcome::Tracked);
    }
    spawn_checked(&command, PlaybackError::MpvStopped, move |cmd| {
        spawn_mpv_untracked(cmd, &request)
    })
    .await?;
    Ok(LaunchOutcome::Untracked(tr!("play-no-runtime-dir")))
}

async fn spawn_checked(
    command: &str,
    stopped: PlaybackError,
    launch: impl FnOnce(&str) -> std::io::Result<()> + Send + 'static,
) -> Result<(), PlaybackError> {
    let cmd = command.to_owned();
    tokio::task::spawn_blocking(move || launch(&cmd))
        .await
        .map_err(|_| stopped)?
        .map_err(|err| PlaybackError::SpawnFailed {
            command: command.to_owned(),
            reason: err.to_string(),
        })
}
