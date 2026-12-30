use super::brightness::{BrightnessController, MIN_BRIGHTNESS};
use super::mpv::{HistorySeed, valid_media_url};
use super::{PlayRequest, next_episode_request, prev_episode_request, stream_title};
use crate::i18n::tr;
use crate::runtime::Account;
use meridian_toolkit::video::{
    QualityOption, StreamHeaders, StreamOptions, StreamSource, VideoError, VideoMetadata,
    VideoPlayer, VideoState,
};
use meridian_toolkit::{Task, Timer};
use movo_core::client::models::{StreamBundle, SubtitleTrack};
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const PLAYER_WINDOW_KEY: &str = "player";
pub const SAVE_INTERVAL: Duration = Duration::from_secs(5);
pub const CONTROLS_HIDE_DELAY: Duration = Duration::from_secs(3);
pub const GESTURE_HUD_HIDE_DELAY: Duration = Duration::from_millis(700);
pub const DOUBLE_TAP_SUPPRESS_WINDOW: Duration = Duration::from_millis(50);
pub const BRIGHTNESS_REFRESH_COOLDOWN: Duration = Duration::from_secs(3);
pub const DEFAULT_DETACHED_SIZE: (f32, f32) = (960.0, 540.0);
const MAX_MIRRORS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageGestureKind {
    Volume,
    Brightness,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveStageDrag {
    pub kind: StageGestureKind,
    pub start_level: f32,
    pub last_applied: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GestureHud {
    pub kind: StageGestureKind,
    pub level: f32,
}

pub fn gesture_kind_for_x(start_x: f32, stage_width: f32) -> StageGestureKind {
    if start_x < stage_width * 0.5 {
        StageGestureKind::Volume
    } else {
        StageGestureKind::Brightness
    }
}

pub fn drag_adjusted_level(
    start_level: f32,
    dy: f32,
    stage_height: f32,
    kind: StageGestureKind,
) -> f32 {
    let span = (stage_height * 0.55).clamp(180.0, 360.0);
    let min_level = match kind {
        StageGestureKind::Volume => 0.0,
        StageGestureKind::Brightness => MIN_BRIGHTNESS,
    };
    (start_level - dy / span).clamp(min_level, 1.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerMode {
    Modal,
    Mini,
    Detached,
}

#[derive(Debug)]
pub enum PlayerStage {
    Loading,
    Ready {
        player: VideoPlayer,
        state: Box<VideoState>,
    },
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct PlayerOpenedPayload {
    pub session_id: u64,
    pub result: Result<VideoPlayer, VideoError>,
}

pub struct BuiltinPlayerSession {
    pub id: u64,
    pub mode: PlayerMode,
    pub fullscreen: bool,
    pub controls_visible: bool,
    pub hide_gen: u64,
    pub hide_timer: Option<Timer>,
    pub last_pointer_wake: Rc<Cell<Option<Instant>>>,
    pub detached_size: (f32, f32),
    pub suppress_tap_until: Option<Instant>,
    pub brightness: Option<BrightnessController>,
    pub brightness_level: Option<f32>,
    pub last_brightness_refresh: Option<Instant>,
    pub active_drag: Option<ActiveStageDrag>,
    pub gesture_hud: Option<GestureHud>,
    pub hud_gen: u64,
    pub hud_timer: Option<Timer>,
    pub request: Arc<PlayRequest>,
    pub bundle: Arc<StreamBundle>,
    pub account: Account,
    pub selected_quality: usize,
    pub stage: PlayerStage,
    pub last_position_secs: f64,
    pub last_duration_secs: f64,
    pub last_saved_at: Option<Instant>,
    pub ended_handled: bool,
    pub user_picked_subtitle: bool,
    pub open_task: Option<Task>,
    pub subtitle_task: Option<Task>,
}

impl BuiltinPlayerSession {
    pub fn loading(
        id: u64,
        mode: PlayerMode,
        fullscreen: bool,
        request: Arc<PlayRequest>,
        bundle: Arc<StreamBundle>,
        account: Account,
        selected_quality: usize,
    ) -> Self {
        Self {
            id,
            mode,
            fullscreen,
            controls_visible: true,
            hide_gen: 0,
            hide_timer: None,
            last_pointer_wake: Rc::new(Cell::new(None)),
            detached_size: DEFAULT_DETACHED_SIZE,
            suppress_tap_until: None,
            brightness: None,
            brightness_level: None,
            last_brightness_refresh: None,
            active_drag: None,
            gesture_hud: None,
            hud_gen: 0,
            hud_timer: None,
            request,
            bundle,
            account,
            selected_quality,
            stage: PlayerStage::Loading,
            last_position_secs: 0.0,
            last_duration_secs: 0.0,
            last_saved_at: None,
            ended_handled: false,
            user_picked_subtitle: false,
            open_task: None,
            subtitle_task: None,
        }
    }

    pub fn should_autohide(&self) -> bool {
        matches!(self.mode, PlayerMode::Modal | PlayerMode::Detached)
            && matches!(
                &self.stage,
                PlayerStage::Ready { state, .. }
                    if state.playing && !state.buffering && !state.ended && state.error.is_none()
            )
    }

    pub fn title(&self) -> String {
        stream_title(&self.request)
    }

    pub fn has_previous_episode(&self) -> bool {
        prev_episode_request(&self.request).is_some()
    }

    pub fn has_next_episode(&self) -> bool {
        next_episode_request(&self.request).is_some()
    }

    pub fn history_seed(&self) -> HistorySeed {
        HistorySeed::from_request(&self.request, self.account.clone())
    }

    pub fn player(&self) -> Option<&VideoPlayer> {
        match &self.stage {
            PlayerStage::Ready { player, .. } => Some(player),
            _ => None,
        }
    }
}

pub fn build_stream_options(
    request: &PlayRequest,
    bundle: &StreamBundle,
    selected_index: usize,
    start_secs: f64,
) -> Option<(String, StreamOptions)> {
    let mut qualities = Vec::new();
    let mut mapped_initial = None;

    for (raw_idx, stream) in bundle.streams.iter().enumerate() {
        let mut valid_urls = ordered_builtin_urls(&stream.urls).into_iter();
        let Some(primary) = valid_urls.next() else {
            continue;
        };
        let mirrors: Vec<String> = valid_urls.take(MAX_MIRRORS).collect();
        let label = if stream.is_premium {
            tr!("details-premium-item", name = stream.quality.as_str())
        } else {
            stream.quality.clone()
        };
        let mut option = QualityOption::new(label, primary).mirrors(mirrors);
        if let Some((width, height)) = resolution_hint(&stream.quality) {
            option = option.resolution(width, height);
        }
        if raw_idx == selected_index {
            mapped_initial = Some(qualities.len());
        }
        qualities.push(option);
    }

    if qualities.is_empty() {
        return None;
    }

    let initial_idx = mapped_initial.unwrap_or(0);
    let chosen = &qualities[initial_idx];
    let primary_url = chosen.url.clone();
    let mirrors = chosen.mirrors.clone();

    let mut options = StreamOptions::new().title(stream_title(request));
    if !bundle.referer.is_empty() {
        options = options.referer(bundle.referer.clone());
    }
    if !bundle.user_agent.is_empty() {
        options = options.user_agent(bundle.user_agent.clone());
    }
    if !mirrors.is_empty() {
        options = options.mirrors(mirrors);
    }
    if start_secs > 1.0 {
        options = options.start_at(Duration::from_secs_f64(start_secs));
    }
    if qualities.len() > 1 {
        options = options.qualities(qualities, initial_idx);
    }

    Some((primary_url, options))
}

pub fn stream_headers(bundle: &StreamBundle) -> StreamHeaders {
    StreamHeaders {
        referer: (!bundle.referer.is_empty()).then(|| bundle.referer.clone()),
        user_agent: (!bundle.user_agent.is_empty()).then(|| bundle.user_agent.clone()),
        custom: Vec::new(),
    }
}

pub fn subtitle_source(track: &SubtitleTrack, headers: &StreamHeaders) -> Option<StreamSource> {
    if !valid_media_url(&track.url) {
        return None;
    }
    let mut source = StreamSource::new(track.url.clone());
    source.headers = headers.clone();
    Some(source)
}

pub fn subtitle_label(track: &SubtitleTrack) -> String {
    if !track.title.is_empty() {
        track.title.clone()
    } else if !track.code.is_empty() {
        track.code.clone()
    } else {
        tr!("player-subtitles-track")
    }
}

pub fn video_metadata(request: &PlayRequest, poster_path: Option<&Path>) -> VideoMetadata {
    let mut metadata = VideoMetadata::new().title(stream_title(request));
    if let Some(translator) = request
        .details
        .translators
        .iter()
        .find(|t| t.id == request.translator_id)
    {
        metadata = metadata.artist(translator.name.clone());
    }
    if request.season.is_some() {
        metadata = metadata.album(request.details.title.clone());
    }
    if let Some(path) = poster_path {
        metadata = metadata.art_url(meridian_desktop::exec::uri_of_path(path));
    }
    metadata
}

pub fn state_visually_changed(
    previous: &VideoState,
    next: &VideoState,
    chrome_visible: bool,
) -> bool {
    let stage_changed = previous.playing != next.playing
        || previous.ended != next.ended
        || previous.buffering != next.buffering
        || previous.subtitle_lines != next.subtitle_lines
        || previous.error != next.error
        || previous.has_audio != next.has_audio;
    if stage_changed || !chrome_visible {
        return stage_changed;
    }
    previous.muted != next.muted
        || (previous.volume - next.volume).abs() > 0.005
        || (previous.rate - next.rate).abs() > 0.005
        || previous.position.as_secs() != next.position.as_secs()
        || previous.duration.as_secs() != next.duration.as_secs()
        || previous.active_audio_track != next.active_audio_track
        || previous.active_subtitle_track != next.active_subtitle_track
        || previous.active_quality != next.active_quality
        || previous.audio_tracks.len() != next.audio_tracks.len()
        || previous.subtitle_tracks.len() != next.subtitle_tracks.len()
        || previous.qualities.len() != next.qualities.len()
}

fn ordered_builtin_urls(urls: &[String]) -> Vec<String> {
    let valid: Vec<String> = urls
        .iter()
        .filter(|url| valid_media_url(url))
        .cloned()
        .collect();
    let Some(first) = valid.first() else {
        return valid;
    };
    if !url_is_hls(first) {
        return valid;
    }
    let primary_origin = url_origin(first);
    let has_same_origin_progressive = valid
        .iter()
        .any(|url| !url_is_hls(url) && url_origin(url) == primary_origin);
    if !has_same_origin_progressive {
        return valid;
    }
    // Progressive URLs use the prefetching HTTP range reader and hardware
    // decoding; grouping them ahead of HLS also keeps byte-range failover off
    // text playlists.
    let mut progressive = Vec::with_capacity(valid.len());
    let mut hls = Vec::new();
    for url in valid {
        if url_is_hls(&url) {
            hls.push(url);
        } else {
            progressive.push(url);
        }
    }
    progressive.extend(hls);
    progressive
}

fn url_is_hls(url: &str) -> bool {
    let trimmed = url.split(['?', '#']).next().unwrap_or(url);
    Path::new(trimmed)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("m3u8") || ext.eq_ignore_ascii_case("m3u"))
}

fn url_origin(url: &str) -> String {
    reqwest::Url::parse(url)
        .map(|parsed| parsed.origin().ascii_serialization())
        .unwrap_or_default()
}

fn resolution_hint(quality: &str) -> Option<(u32, u32)> {
    if quality.contains("2160") || quality.contains("4K") {
        Some((3840, 2160))
    } else if quality.contains("1440") || quality.contains("2K") {
        Some((2560, 1440))
    } else if quality.contains("1080") {
        Some((1920, 1080))
    } else if quality.contains("720") {
        Some((1280, 720))
    } else if quality.contains("480") {
        Some((854, 480))
    } else if quality.contains("360") {
        Some((640, 360))
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
