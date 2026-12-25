pub mod apps;
pub mod brightness;
pub mod builtin;
pub mod mpv;

use crate::i18n::tr;
use movo_core::client::models::{MediaDetails, StreamBundle, SubtitleTrack};
use std::path::Path;

pub const QUALITIES: [&str; 6] = ["360p", "480p", "720p", "1080p", "1080p Ultra", "4K (2160p)"];

/// Ordered player modes matching the Settings player picker.
pub const PLAYERS: [&str; 6] = ["builtin", "mpv", "vlc", "ask", "default", ""];

#[derive(Debug, Clone)]
pub struct PlayRequest {
    pub details: MediaDetails,
    pub translator_id: i64,
    pub season: Option<i64>,
    pub episode: Option<i64>,
}

#[derive(Debug, Clone)]
pub enum PlaybackEvent {
    Ended(mpv::HistorySeed),
    TrackingLost(mpv::HistorySeed, String),
    Failed(mpv::HistorySeed, String),
    Closed(mpv::HistorySeed),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerKind {
    BuiltIn,
    Default,
    Ask,
    Mpv,
    Vlc,
    Other,
}

pub fn player_kind(command: &str) -> PlayerKind {
    let command = command.trim();
    if command == "builtin" {
        return PlayerKind::BuiltIn;
    }
    if command.is_empty() || matches!(command, "default" | "xdg-open" | "gio") {
        return PlayerKind::Default;
    }
    if command == "ask" {
        return PlayerKind::Ask;
    }
    let binary = Path::new(command)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(command);
    if binary.eq_ignore_ascii_case("mpv") {
        PlayerKind::Mpv
    } else if binary.eq_ignore_ascii_case("vlc") {
        PlayerKind::Vlc
    } else {
        PlayerKind::Other
    }
}

pub fn on_path(command: &str) -> bool {
    let path = Path::new(command);
    if path.is_absolute() {
        return path.is_file();
    }
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(path).is_file()))
        .unwrap_or(false)
}

pub fn default_stream_index(bundle: &StreamBundle, preferred_quality: &str) -> usize {
    bundle
        .streams
        .iter()
        .position(|stream| stream.quality == preferred_quality)
        .or_else(|| {
            bundle
                .streams
                .iter()
                .position(|stream| stream.quality.contains(preferred_quality))
        })
        .unwrap_or(0)
}

pub fn default_subtitle(bundle: &StreamBundle) -> Option<SubtitleTrack> {
    bundle
        .subtitles
        .iter()
        .find(|track| track.is_default)
        .cloned()
}

pub fn quality_labels(bundle: &StreamBundle) -> Vec<String> {
    bundle
        .streams
        .iter()
        .map(|stream| {
            if stream.is_premium {
                tr!("details-premium-item", name = stream.quality.as_str())
            } else {
                stream.quality.clone()
            }
        })
        .collect()
}

pub fn prev_episode_request(current: &PlayRequest) -> Option<PlayRequest> {
    adjacent_episode_request(current, -1)
}

pub fn next_episode_request(current: &PlayRequest) -> Option<PlayRequest> {
    adjacent_episode_request(current, 1)
}

fn adjacent_episode_request(current: &PlayRequest, delta: isize) -> Option<PlayRequest> {
    let (season_id, episode_id) = (current.season?, current.episode?);
    let season = current
        .details
        .seasons
        .iter()
        .find(|season| season.id == season_id)?;
    let position = season
        .episodes
        .iter()
        .position(|episode| episode.id == episode_id)?;
    let target = position.checked_add_signed(delta)?;
    let neighbor = season.episodes.get(target)?;
    Some(PlayRequest {
        details: current.details.clone(),
        translator_id: current.translator_id,
        season: Some(season_id),
        episode: Some(neighbor.id),
    })
}

pub fn stream_title(request: &PlayRequest) -> String {
    match (request.season, request.episode) {
        (Some(season), Some(episode)) => {
            format!("{} · S{season:02}E{episode:02}", request.details.title)
        }
        _ => request.details.title.clone(),
    }
}

#[cfg(test)]
mod tests;
