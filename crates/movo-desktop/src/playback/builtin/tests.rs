use super::{
    MIN_BRIGHTNESS, StageGestureKind, build_stream_options, drag_adjusted_level,
    gesture_kind_for_x, resolution_hint, subtitle_source,
};
use crate::playback::PlayRequest;
use movo_core::client::models::{
    MediaDetails, MediaType, StreamBundle, StreamEntry, SubtitleTrack,
};
use std::time::Duration;

fn sample_request() -> PlayRequest {
    PlayRequest {
        details: MediaDetails {
            id: 7,
            title: "Movie".to_owned(),
            orig_title: None,
            url: "/films/7-movie.html".to_owned(),
            poster_url: None,
            poster_hq_url: None,
            description: String::new(),
            year: None,
            media_type: MediaType::Movie,
            rating_rezka: None,
            rating_imdb: None,
            rating_kp: None,
            genres: Vec::new(),
            countries: Vec::new(),
            directors: Vec::new(),
            actors: Vec::new(),
            duration: None,
            translators: Vec::new(),
            seasons: Vec::new(),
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
        translator_id: 1,
        season: None,
        episode: None,
    }
}

#[test]
fn builds_stream_options_with_headers_mirrors_and_qualities() {
    let bundle = StreamBundle {
        id: 7,
        translator_id: 1,
        season: None,
        episode: None,
        streams: vec![
            StreamEntry {
                quality: "720p".to_owned(),
                is_premium: false,
                urls: vec!["https://cdn1.example/720.mp4".to_owned()],
            },
            StreamEntry {
                quality: "1080p".to_owned(),
                is_premium: false,
                urls: vec![
                    "https://cdn1.example/1080.mp4".to_owned(),
                    "https://cdn2.example/1080.mp4".to_owned(),
                    "javascript:bad".to_owned(),
                ],
            },
        ],
        subtitles: Vec::new(),
        storyboard_url: None,
        storyboard: Vec::new(),
        user_agent: "MovoTest/1.0".to_owned(),
        referer: "https://hdrzk.org/".to_owned(),
    };

    let (url, opts) =
        build_stream_options(&sample_request(), &bundle, 1, 95.5).expect("valid options");
    assert_eq!(url, "https://cdn1.example/1080.mp4");
    assert_eq!(opts.mirrors, vec!["https://cdn2.example/1080.mp4"]);
    assert_eq!(opts.headers.referer.as_deref(), Some("https://hdrzk.org/"));
    assert_eq!(opts.headers.user_agent.as_deref(), Some("MovoTest/1.0"));
    assert_eq!(opts.start_at, Duration::from_secs_f64(95.5));
    assert_eq!(opts.qualities.len(), 2);
    assert_eq!(opts.initial_quality, 1);
    assert_eq!(opts.qualities[1].resolution, Some((1920, 1080)));
}

#[test]
fn prefers_same_origin_mp4_over_hls_and_groups_mp4_mirrors_first() {
    let bundle = StreamBundle {
        id: 7,
        translator_id: 1,
        season: None,
        episode: None,
        streams: vec![
            StreamEntry {
                quality: "1080p".to_owned(),
                is_premium: false,
                urls: vec![
                    "https://stream.voidboost.cc/1080.mp4:hls:manifest.m3u8".to_owned(),
                    "https://stream.voidboost.cc/1080.mp4".to_owned(),
                    "https://stream.voidboost.one/1080.mp4:hls:manifest.m3u8".to_owned(),
                    "https://stream.voidboost.one/1080.mp4".to_owned(),
                ],
            },
            StreamEntry {
                quality: "720p".to_owned(),
                is_premium: false,
                urls: vec![
                    "https://stream.voidboost.cc/720.mp4:hls:manifest.m3u8".to_owned(),
                    "https://stream.voidboost.one/720.mp4:hls:manifest.m3u8".to_owned(),
                ],
            },
        ],
        subtitles: Vec::new(),
        storyboard_url: None,
        storyboard: Vec::new(),
        user_agent: String::new(),
        referer: String::new(),
    };

    let (url, opts) =
        build_stream_options(&sample_request(), &bundle, 0, 0.0).expect("valid options");
    assert_eq!(url, "https://stream.voidboost.cc/1080.mp4");
    assert_eq!(
        opts.mirrors,
        vec![
            "https://stream.voidboost.one/1080.mp4",
            "https://stream.voidboost.cc/1080.mp4:hls:manifest.m3u8",
            "https://stream.voidboost.one/1080.mp4:hls:manifest.m3u8",
        ]
    );

    let (hls_url, hls_opts) =
        build_stream_options(&sample_request(), &bundle, 1, 0.0).expect("valid options");
    assert_eq!(
        hls_url,
        "https://stream.voidboost.cc/720.mp4:hls:manifest.m3u8"
    );
    assert_eq!(
        hls_opts.mirrors,
        vec!["https://stream.voidboost.one/720.mp4:hls:manifest.m3u8"]
    );
}

#[test]
fn rejects_invalid_stream_and_subtitle_urls() {
    let bundle = StreamBundle {
        id: 7,
        translator_id: 1,
        season: None,
        episode: None,
        streams: vec![StreamEntry {
            quality: "720p".to_owned(),
            is_premium: false,
            urls: vec!["file:///etc/passwd".to_owned()],
        }],
        subtitles: Vec::new(),
        storyboard_url: None,
        storyboard: Vec::new(),
        user_agent: String::new(),
        referer: String::new(),
    };
    assert!(build_stream_options(&sample_request(), &bundle, 0, 0.0).is_none());

    let bad_sub = SubtitleTrack {
        code: "en".to_owned(),
        title: "English".to_owned(),
        url: "file:///tmp/sub.vtt".to_owned(),
        language_code: Some("en".to_owned()),
        is_default: false,
    };
    assert!(subtitle_source(&bad_sub, &Default::default()).is_none());
    assert_eq!(resolution_hint("4K (2160p)"), Some((3840, 2160)));
}

#[test]
fn stage_gesture_maps_left_to_volume_right_to_brightness_and_clamps_vertical_slide() {
    assert_eq!(gesture_kind_for_x(120.0, 1000.0), StageGestureKind::Volume);
    assert_eq!(
        gesture_kind_for_x(520.0, 1000.0),
        StageGestureKind::Brightness
    );

    let louder = drag_adjusted_level(0.5, -100.0, 600.0, StageGestureKind::Volume);
    assert!(louder > 0.7 && louder < 0.9);
    assert_eq!(
        drag_adjusted_level(0.2, 500.0, 600.0, StageGestureKind::Volume),
        0.0
    );
    assert_eq!(
        drag_adjusted_level(0.2, 500.0, 600.0, StageGestureKind::Brightness),
        MIN_BRIGHTNESS
    );
    assert_eq!(
        drag_adjusted_level(0.8, -500.0, 600.0, StageGestureKind::Brightness),
        1.0
    );
}
