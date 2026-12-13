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
mod tests {
    use super::{PlayRequest, PlayerKind, default_stream_index, next_episode_request, player_kind};
    use movo_core::client::models::{
        Episode, MediaDetails, MediaType, Season, StreamBundle, StreamEntry,
    };

    #[test]
    fn classifies_player_commands() {
        assert_eq!(player_kind("builtin"), PlayerKind::BuiltIn);
        assert_eq!(player_kind("mpv"), PlayerKind::Mpv);
        assert_eq!(player_kind("/usr/bin/mpv"), PlayerKind::Mpv);
        assert_eq!(player_kind("vlc"), PlayerKind::Vlc);
        assert_eq!(player_kind("ask"), PlayerKind::Ask);
        assert_eq!(player_kind("default"), PlayerKind::Default);
        assert_eq!(player_kind(""), PlayerKind::Default);
        assert_eq!(player_kind("celluloid"), PlayerKind::Other);
    }

    #[test]
    fn picks_preferred_quality_or_first() {
        let bundle = StreamBundle {
            id: 1,
            translator_id: 1,
            season: None,
            episode: None,
            streams: vec![
                StreamEntry {
                    quality: "1080p".to_owned(),
                    is_premium: false,
                    urls: vec!["https://cdn.example/1080.mp4".to_owned()],
                },
                StreamEntry {
                    quality: "720p".to_owned(),
                    is_premium: false,
                    urls: vec!["https://cdn.example/720.mp4".to_owned()],
                },
            ],
            subtitles: Vec::new(),
            storyboard_url: None,
            storyboard: Vec::new(),
            user_agent: String::new(),
            referer: String::new(),
        };
        assert_eq!(default_stream_index(&bundle, "720p"), 1);
        assert_eq!(default_stream_index(&bundle, "4K"), 0);
    }

    #[test]
    fn finds_next_episode_in_season() {
        let request = PlayRequest {
            details: MediaDetails {
                id: 1,
                title: "Show".to_owned(),
                orig_title: None,
                url: "/series/1-show.html".to_owned(),
                poster_url: None,
                poster_hq_url: None,
                description: String::new(),
                year: None,
                media_type: MediaType::TVSeries,
                rating_rezka: None,
                rating_imdb: None,
                rating_kp: None,
                genres: Vec::new(),
                countries: Vec::new(),
                directors: Vec::new(),
                actors: Vec::new(),
                duration: None,
                translators: Vec::new(),
                seasons: vec![Season {
                    id: 1,
                    title: "Season 1".to_owned(),
                    episodes: vec![
                        Episode {
                            id: 1,
                            season_id: 1,
                            title: "Ep 1".to_owned(),
                            watch_id: None,
                            is_watched: false,
                        },
                        Episode {
                            id: 2,
                            season_id: 1,
                            title: "Ep 2".to_owned(),
                            watch_id: None,
                            is_watched: false,
                        },
                    ],
                }],
                franchises: Vec::new(),
                genre_links: Vec::new(),
                country_links: Vec::new(),
                directors_details: Vec::new(),
                actors_details: Vec::new(),
                ratings: Vec::new(),
                voice_ratings: Vec::new(),
                schedules: Vec::new(),
                related: Vec::new(),
                included_in: Vec::new(),
                from_collections: Vec::new(),
                has_trailer: false,
                has_posted_rating: false,
                favorite_category_ids: Vec::new(),
            },
            translator_id: 238,
            season: Some(1),
            episode: Some(1),
        };
        let next = next_episode_request(&request).expect("next episode");
        assert_eq!((next.season, next.episode), (Some(1), Some(2)));
        assert!(next_episode_request(&next).is_none());
        let prev = super::prev_episode_request(&next).expect("previous episode");
        assert_eq!((prev.season, prev.episode), (Some(1), Some(1)));
        assert!(super::prev_episode_request(&prev).is_none());
    }
}
