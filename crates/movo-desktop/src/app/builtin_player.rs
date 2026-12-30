use super::MovoApp;
use crate::i18n::tr;
use crate::message::{Message, PlayerShortcut};
use crate::playback::brightness::BrightnessController;
use crate::playback::builtin::{
    BuiltinPlayerSession, PLAYER_WINDOW_KEY, PlayerMode, PlayerOpenedPayload, PlayerStage,
    SAVE_INTERVAL, build_stream_options, state_visually_changed, stream_headers, subtitle_label,
    subtitle_source, video_metadata,
};
use crate::playback::mpv::{HistorySeed, persist};
use crate::playback::{PlayRequest, next_episode_request, on_path, prev_episode_request};
use crate::runtime::{self, Account, accepts};
use meridian_toolkit::video::{MprisIdentity, VideoEvent, VideoPlayer, VideoState};
use movo_core::client::models::StreamBundle;
use movo_core::storage::history::WatchHistory;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

const KEYBOARD_SEEK_STEP: Duration = Duration::from_secs(5);
const KEYBOARD_VOLUME_STEP: f32 = 0.05;

mod gestures;

use gestures::{schedule_controls_autohide, sync_controls_visibility};

impl MovoApp {
    pub(super) fn handle_builtin_player(&mut self, message: Message) -> bool {
        match message {
            Message::PlayerResumeReady {
                session_id,
                start_secs,
                duration_secs,
            } => {
                self.on_player_resume_ready(session_id, start_secs, duration_secs);
                true
            }
            Message::PlayerOpened(session_id) => {
                self.on_player_opened(session_id);
                true
            }
            Message::PlayerSubtitlesLoaded {
                session_id,
                default_index,
            } => {
                self.on_player_subtitles_loaded(session_id, default_index);
                true
            }
            Message::PlayerStateUpdated(state) => self.on_player_state_updated(*state),
            Message::PlayerEvent(event) => {
                self.on_player_event(event);
                true
            }
            Message::PlayerShortcut(shortcut) => self.on_player_shortcut(shortcut),
            Message::PlayerRevealControls => self.reveal_player_controls(),
            Message::PlayerToggleControls => self.toggle_player_controls(),
            Message::PlayerHideControls(generation) => self.hide_player_controls(generation),
            Message::PlayerStageDoubleTap => self.on_player_stage_double_tap(),
            Message::PlayerStageDrag(drag) => self.on_player_stage_drag(*drag),
            Message::PlayerDetachedGeometry { width, height } => {
                if let Some(session) = self.player.as_mut() {
                    session.detached_size = (width, height);
                }
                false
            }
            Message::PlayerBrightnessSynced(level) => self.on_player_brightness_synced(level),
            Message::PlayerHideGestureHud(generation) => self.hide_player_gesture_hud(generation),
            Message::PlayerSetMode(mode) => self.set_player_mode(mode),
            Message::PlayerSetFullscreen(fullscreen) => self.set_player_fullscreen(fullscreen),
            Message::PlayerEscape => {
                self.on_player_escape();
                true
            }
            Message::PlayerPreviousEpisode => {
                self.play_adjacent_episode(false);
                true
            }
            Message::PlayerNextEpisode => {
                self.play_adjacent_episode(true);
                true
            }
            Message::PlayerRetry => {
                self.retry_builtin_player();
                true
            }
            Message::PlayerOpenExternal => {
                self.open_builtin_in_external();
                true
            }
            Message::PlayerClose => {
                self.close_builtin_player();
                true
            }
            Message::PlayerProgressSaved(account) => {
                if accepts(&self.client, &Some(account)) {
                    self.refresh_history_after_playback();
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    pub(super) fn open_builtin_player(
        &mut self,
        request: Arc<PlayRequest>,
        bundle: Arc<StreamBundle>,
        index: usize,
        account: Account,
    ) {
        let previous = self.player.take();
        let (mode, fullscreen) = previous
            .as_ref()
            .map(|existing| (existing.mode, existing.fullscreen))
            .unwrap_or((PlayerMode::Modal, false));

        let carried_brightness = previous.map(|mut prev| {
            persist_session_progress(&prev, prev.ended_handled, None);
            (
                prev.detached_size,
                prev.brightness.take(),
                prev.brightness_level,
                prev.last_brightness_refresh,
            )
        });

        if mode == PlayerMode::Modal {
            self.modal = None;
        }

        let session_id = self.alloc_player_id();
        let mut session = BuiltinPlayerSession::loading(
            session_id,
            mode,
            fullscreen,
            Arc::clone(&request),
            bundle,
            account.clone(),
            index,
        );
        if let Some((detached_size, brightness, level, refreshed)) = carried_brightness {
            session.detached_size = detached_size;
            session.brightness = brightness;
            session.brightness_level = level;
            session.last_brightness_refresh = refreshed;
        } else {
            let remote = self.remote.clone();
            session.brightness = Some(BrightnessController::start(move |level| {
                remote.send(Message::PlayerBrightnessSynced(level));
            }));
            session.last_brightness_refresh = Some(Instant::now());
        }

        let user_id = account.user_id;
        let media_id = request.details.id;
        let season = request.season;
        let episode = request.episode;
        session.open_task = Some(self.sender.spawn_blocking(move || {
            let saved = WatchHistory::load(&user_id)
                .ok()
                .and_then(|history| history.get_entry(media_id, season, episode).cloned());
            let (start_secs, duration_secs) = match saved {
                Some(entry) if !entry.is_finished() => (entry.position_secs, entry.duration_secs),
                _ => (0.0, 0.0),
            };
            Message::PlayerResumeReady {
                session_id,
                start_secs,
                duration_secs,
            }
        }));

        self.player = Some(session);
    }

    fn alloc_player_id(&mut self) -> u64 {
        let id = self.next_player_id;
        self.next_player_id = self.next_player_id.wrapping_add(1).max(1);
        id
    }

    fn on_player_resume_ready(&mut self, session_id: u64, start_secs: f64, duration_secs: f64) {
        let Some(session) = self.player.as_mut().filter(|s| s.id == session_id) else {
            return;
        };
        session.last_position_secs = start_secs;
        session.last_duration_secs = duration_secs;

        let Some((url, options)) = build_stream_options(
            &session.request,
            &session.bundle,
            session.selected_quality,
            start_secs,
        ) else {
            session.stage = PlayerStage::Failed(tr!("play-no-url"));
            session.open_task = None;
            return;
        };

        let sink = self.sender.frame_sink();
        let pending = Rc::clone(&self.pending_player);
        session.open_task = Some(self.sender.spawn(async move {
            let result = VideoPlayer::open_url(url, options, sink).await;
            *pending.borrow_mut() = Some(PlayerOpenedPayload { session_id, result });
            Message::PlayerOpened(session_id)
        }));
    }

    fn on_player_opened(&mut self, session_id: u64) {
        let Some(payload) = self
            .pending_player
            .borrow_mut()
            .take()
            .filter(|p| p.session_id == session_id)
        else {
            return;
        };
        let Some(session) = self.player.as_mut().filter(|s| s.id == payload.session_id) else {
            return;
        };
        session.open_task = None;
        let player = match payload.result {
            Ok(player) => player,
            Err(error) => {
                session.stage = PlayerStage::Failed(error.to_string());
                return;
            }
        };

        let poster_path = session
            .request
            .details
            .poster_url
            .as_deref()
            .and_then(|url| self.posters.path(url))
            .map(PathBuf::as_path);
        start_opened_player(&self.sender, session, player, poster_path);
        schedule_controls_autohide(&self.sender, session);

        let request = Arc::clone(&session.request);
        let account = session.account.clone();
        self.sync_watch(request, account);
    }

    fn on_player_subtitles_loaded(&mut self, session_id: u64, default_index: Option<usize>) {
        let Some(session) = self.player.as_mut().filter(|s| s.id == session_id) else {
            return;
        };
        session.subtitle_task = None;
        if !session.user_picked_subtitle
            && let PlayerStage::Ready { player, state } = &mut session.stage
        {
            player.select_subtitle_track(default_index);
            **state = player.state();
        }
    }

    fn on_player_state_updated(&mut self, next: VideoState) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        let (changed, ended_now) = apply_video_state(session, next);
        let controls_changed = sync_controls_visibility(&self.sender, session);
        if ended_now {
            self.handle_player_ended();
        }
        changed || controls_changed
    }

    fn handle_player_ended(&mut self) {
        let Some(session) = self.player.as_ref() else {
            return;
        };
        let auto_next_req = (self.settings.auto_next_episode
            && accepts(&self.client, &Some(session.account.clone())))
        .then(|| next_episode_request(&session.request))
        .flatten();
        persist_session_progress(session, true, Some(self.remote.clone()));
        if let Some(next_req) = auto_next_req {
            self.begin_play(next_req);
        }
    }

    fn on_player_event(&mut self, event: VideoEvent) {
        let Some(session) = self.player.as_mut() else {
            return;
        };
        if matches!(event, VideoEvent::SelectSubtitleTrack(_)) {
            session.user_picked_subtitle = true;
        }
        if let VideoEvent::SelectQuality(index) = event {
            session.selected_quality = index;
        }
        let pausing = matches!(event, VideoEvent::TogglePlay)
            && matches!(
                &session.stage,
                PlayerStage::Ready { state, .. } if state.playing
            );
        if let PlayerStage::Ready { player, state } = &mut session.stage {
            player.apply(event);
            **state = player.state();
        }
        session.controls_visible = true;
        schedule_controls_autohide(&self.sender, session);
        if pausing {
            persist_session_progress(session, false, None);
            session.last_saved_at = Some(Instant::now());
        }
    }

    fn on_player_shortcut(&mut self, shortcut: PlayerShortcut) -> bool {
        let Some(PlayerStage::Ready { player, state }) =
            self.player.as_ref().map(|session| &session.stage)
        else {
            return false;
        };
        if state.error.is_some() {
            return false;
        }
        let live = player.state();
        let event = match shortcut {
            PlayerShortcut::SeekBack => {
                VideoEvent::Seek(live.position.saturating_sub(KEYBOARD_SEEK_STEP))
            }
            PlayerShortcut::SeekForward => {
                let target = live.position + KEYBOARD_SEEK_STEP;
                let clamped = if live.duration.is_zero() {
                    target
                } else {
                    target.min(live.duration)
                };
                VideoEvent::Seek(clamped)
            }
            PlayerShortcut::VolumeUp => {
                if !live.has_audio {
                    return false;
                }
                VideoEvent::SetVolume((live.volume + KEYBOARD_VOLUME_STEP).clamp(0.0, 1.0))
            }
            PlayerShortcut::VolumeDown => {
                if !live.has_audio {
                    return false;
                }
                VideoEvent::SetVolume((live.volume - KEYBOARD_VOLUME_STEP).clamp(0.0, 1.0))
            }
        };
        self.on_player_event(event);
        true
    }

    fn set_player_mode(&mut self, next_mode: PlayerMode) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        if session.mode == next_mode {
            return false;
        }
        let prev_mode = session.mode;
        if session.fullscreen {
            session.fullscreen = false;
            match prev_mode {
                PlayerMode::Modal => self.sender.fullscreen(false),
                PlayerMode::Detached => self.sender.fullscreen_window(PLAYER_WINDOW_KEY, false),
                PlayerMode::Mini => {}
            }
        }
        session.mode = next_mode;
        session.active_drag = None;
        session.gesture_hud = None;
        session.hud_timer = None;
        session.controls_visible = true;
        schedule_controls_autohide(&self.sender, session);
        if matches!(next_mode, PlayerMode::Modal | PlayerMode::Mini) {
            self.window_visible = true;
        }
        if next_mode == PlayerMode::Modal {
            self.modal = None;
        } else if prev_mode == PlayerMode::Modal {
            self.bump_scroll_restore();
        }
        true
    }

    fn set_player_fullscreen(&mut self, fullscreen: bool) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        if session.mode == PlayerMode::Mini {
            if !fullscreen {
                return false;
            }
            session.mode = PlayerMode::Modal;
            self.modal = None;
            self.window_visible = true;
        }
        session.fullscreen = fullscreen;
        session.controls_visible = true;
        schedule_controls_autohide(&self.sender, session);
        match session.mode {
            PlayerMode::Modal => self.sender.fullscreen(fullscreen),
            PlayerMode::Detached => self.sender.fullscreen_window(PLAYER_WINDOW_KEY, fullscreen),
            PlayerMode::Mini => {}
        }
        true
    }

    fn on_player_escape(&mut self) {
        let Some(session) = self.player.as_ref() else {
            return;
        };
        if session.fullscreen {
            self.set_player_fullscreen(false);
        } else {
            self.close_builtin_player();
        }
    }

    fn play_adjacent_episode(&mut self, forward: bool) {
        let next = self.player.as_ref().and_then(|session| {
            if forward {
                next_episode_request(&session.request)
            } else {
                prev_episode_request(&session.request)
            }
        });
        if let Some(request) = next {
            self.begin_play(request);
        }
    }

    fn retry_builtin_player(&mut self) {
        let Some(session) = self.player.as_ref() else {
            return;
        };
        let request = Arc::clone(&session.request);
        let bundle = Arc::clone(&session.bundle);
        let index = session.selected_quality;
        let account = session.account.clone();
        self.open_builtin_player(request, bundle, index, account);
    }

    fn open_builtin_in_external(&mut self) {
        let Some(session) = self.take_and_close_player() else {
            return;
        };
        persist_session_progress(&session, session.ended_handled, None);
        let command = if on_path("mpv") {
            "mpv".to_owned()
        } else {
            "ask".to_owned()
        };
        self.launch_external_stream(
            session.request,
            session.bundle,
            session.selected_quality,
            session.account,
            command,
        );
    }

    pub(super) fn pause_attached_player_on_hide(&mut self) {
        let Some(session) = self.player.as_mut() else {
            return;
        };
        if !matches!(session.mode, PlayerMode::Modal | PlayerMode::Mini) {
            return;
        }
        if session.fullscreen {
            session.fullscreen = false;
            self.sender.fullscreen(false);
        }
        if let PlayerStage::Ready { player, state } = &mut session.stage {
            player.pause();
            **state = player.state();
        }
        persist_session_progress(session, false, None);
        session.last_saved_at = Some(Instant::now());
    }

    pub(super) fn close_builtin_player(&mut self) {
        if let Some(session) = self.take_and_close_player() {
            persist_session_progress(&session, session.ended_handled, Some(self.remote.clone()));
        }
    }

    fn take_and_close_player(&mut self) -> Option<BuiltinPlayerSession> {
        let session = self.player.take()?;
        if session.mode == PlayerMode::Modal {
            self.bump_scroll_restore();
        }
        if session.fullscreen {
            match session.mode {
                PlayerMode::Modal => self.sender.fullscreen(false),
                PlayerMode::Detached => self.sender.fullscreen_window(PLAYER_WINDOW_KEY, false),
                PlayerMode::Mini => {}
            }
        }
        Some(session)
    }
}

fn start_opened_player(
    sender: &meridian_toolkit::Sender<Message>,
    session: &mut BuiltinPlayerSession,
    player: VideoPlayer,
    poster_path: Option<&std::path::Path>,
) {
    player.enable_mpris(MprisIdentity::new("Movo", crate::APP_ID));
    player.set_metadata(video_metadata(&session.request, poster_path));
    player.play();

    let state = player.state();
    if state.duration.as_secs_f64() > 0.0 {
        session.last_duration_secs = state.duration.as_secs_f64();
    }
    session.stage = PlayerStage::Ready {
        player: player.clone(),
        state: Box::new(state),
    };
    session.last_saved_at = Some(Instant::now());

    if !session.bundle.subtitles.is_empty() {
        let bundle = Arc::clone(&session.bundle);
        let session_id = session.id;
        session.subtitle_task = Some(sender.spawn(async move {
            let default_index = load_remote_subtitles(&player, &bundle).await;
            Message::PlayerSubtitlesLoaded {
                session_id,
                default_index,
            }
        }));
    }
}

fn apply_video_state(session: &mut BuiltinPlayerSession, next: VideoState) -> (bool, bool) {
    let duration = next.duration.as_secs_f64();
    let position = next.position.as_secs_f64();
    if duration > 0.0 {
        session.last_duration_secs = duration;
    }
    if position > 0.0 || next.ended {
        session.last_position_secs = position;
    }

    let was_error =
        matches!(&session.stage, PlayerStage::Ready { state, .. } if state.error.is_some());
    let chrome_visible = session.controls_visible
        && matches!(session.mode, PlayerMode::Modal | PlayerMode::Detached);
    let mut changed = false;
    if let PlayerStage::Ready { state, .. } = &mut session.stage {
        changed = state_visually_changed(state, &next, chrome_visible);
        **state = next.clone();
    }

    let mut ended_now = false;
    if next.error.is_some() && !was_error {
        persist_session_progress(session, false, None);
        session.last_saved_at = Some(Instant::now());
    } else if next.ended && !session.ended_handled {
        session.ended_handled = true;
        session.last_saved_at = Some(Instant::now());
        ended_now = true;
    } else if !next.ended {
        session.ended_handled = false;
        let due = session
            .last_saved_at
            .is_none_or(|saved| saved.elapsed() >= SAVE_INTERVAL);
        if next.playing && due {
            persist_session_progress(session, false, None);
            session.last_saved_at = Some(Instant::now());
        }
    }
    (changed, ended_now)
}

fn progress_snapshot(
    session: &BuiltinPlayerSession,
    ended: bool,
) -> Option<(HistorySeed, f64, f64)> {
    let duration = session.last_duration_secs;
    let position = if ended && duration > 0.0 {
        duration
    } else {
        session.last_position_secs
    };
    if position <= 0.0 && duration <= 0.0 {
        return None;
    }
    Some((session.history_seed(), position, duration))
}

async fn persist_then_notify<F, Fut>(persist_op: F, on_done: impl FnOnce())
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<(), crate::error::PlaybackError>>,
{
    if let Err(error) = persist_op().await {
        tracing::warn!("Could not save playback progress: {error}");
    }
    on_done();
}

fn persist_session_progress(
    session: &BuiltinPlayerSession,
    ended: bool,
    notify_refresh: Option<meridian_toolkit::RemoteSender<Message>>,
) {
    let Some((history, position, duration)) = progress_snapshot(session, ended) else {
        if let Some(remote) = notify_refresh {
            let _ = remote.send(Message::PlayerProgressSaved(session.account.clone()));
        }
        return;
    };
    let account = history.account.clone();
    runtime::runtime().spawn(async move {
        persist_then_notify(
            || persist(history, position, duration),
            move || {
                if let Some(remote) = notify_refresh {
                    let _ = remote.send(Message::PlayerProgressSaved(account));
                }
            },
        )
        .await;
    });
}

async fn load_remote_subtitles(player: &VideoPlayer, bundle: &StreamBundle) -> Option<usize> {
    let headers = stream_headers(bundle);
    let mut default_loaded = None;
    for track in &bundle.subtitles {
        let Some(source) = subtitle_source(track, &headers) else {
            continue;
        };
        let label = subtitle_label(track);
        match player
            .add_subtitle_url(source, label, track.language_code.clone())
            .await
        {
            Ok(loaded_index) => {
                if track.is_default && default_loaded.is_none() {
                    default_loaded = Some(loaded_index);
                }
            }
            Err(error) => {
                tracing::warn!("Could not load subtitle track {}: {error}", track.url);
            }
        }
    }
    default_loaded
}

#[cfg(test)]
mod tests;
