use super::{
    PlayRequest, PlayerKind, default_stream_index, next_episode_request, player_kind,
    prev_episode_request,
};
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
    let prev = prev_episode_request(&next).expect("previous episode");
    assert_eq!((prev.season, prev.episode), (Some(1), Some(1)));
    assert!(prev_episode_request(&prev).is_none());
}
