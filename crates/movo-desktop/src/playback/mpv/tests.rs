use super::{HistorySeed, LaunchRequest, MpvEvent, mpv_command, parse_event, valid_media_url};
use crate::runtime::Account;
use movo_core::client::models::{MediaDetails, MediaType};

fn sample_request() -> LaunchRequest {
    LaunchRequest {
        url: "https://cdn.example/stream.mp4".to_owned(),
        subtitle: None,
        title: "Title".to_owned(),
        user_agent: "MovoTest".to_owned(),
        referer: "https://hdrzk.org/".to_owned(),
        start_secs: 42.5,
        duration_secs: 120.0,
        history: HistorySeed {
            details: MediaDetails {
                id: 1,
                title: "Title".to_owned(),
                orig_title: None,
                url: "/films/1-title.html".to_owned(),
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
            translator_id: 238,
            season: None,
            episode: None,
            account: Account {
                generation: 1,
                user_id: "42".to_owned(),
            },
        },
    }
}

#[test]
fn mpv_places_options_before_double_dash() {
    let cmd = mpv_command("mpv", &sample_request(), None);
    let args: Vec<_> = cmd
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let sep = args.iter().position(|arg| arg == "--").expect("separator");
    assert_eq!(args[sep + 1], "https://cdn.example/stream.mp4");
    assert!(args[..sep].contains(&"--title=Title".to_owned()));
    assert!(args[..sep].contains(&"--referrer=https://hdrzk.org/".to_owned()));
    assert!(args[..sep].contains(&"--user-agent=MovoTest".to_owned()));
}

#[test]
fn parses_mpv_ipc_events() {
    assert_eq!(
        parse_event(r#"{"event":"property-change","name":"playback-time","data":12.5}"#),
        Some(MpvEvent::Position(12.5))
    );
    assert_eq!(
        parse_event(r#"{"event":"end-file","reason":"eof"}"#),
        Some(MpvEvent::Ended)
    );
    assert_eq!(
        parse_event(r#"{"event":"end-file","reason":"error","file_error":"forbidden"}"#),
        Some(MpvEvent::Failed("forbidden".to_owned()))
    );
}

#[test]
fn rejects_non_http_or_newline_media_urls() {
    assert!(valid_media_url("https://cdn.example/video.mp4"));
    assert!(!valid_media_url("file:///etc/passwd"));
    assert!(!valid_media_url("https://cdn.example/a\nb"));
}
