use super::{
    BoundedLine, HistorySeed, LaunchRequest, MAX_IPC_DISCARD_BYTES, MAX_IPC_LINE_BYTES, MpvEvent,
    mpv_command, parse_event, read_bounded_line, valid_media_url, vlc_command,
};
use crate::runtime::Account;
use movo_core::client::models::{MediaDetails, MediaType};
use std::io::Cursor;
use tokio::io::BufReader;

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
fn vlc_places_options_before_double_dash() {
    let cmd = vlc_command("vlc", &sample_request());
    let args: Vec<_> = cmd
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let sep = args.iter().position(|arg| arg == "--").expect("separator");
    assert_eq!(args[sep + 1], "https://cdn.example/stream.mp4");
    assert!(args[..sep].contains(&"--meta-title=Title".to_owned()));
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

#[test]
fn read_bounded_line_caps_oversized_lines_and_recovers_next_event() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("current-thread tokio runtime");
    rt.block_on(async {
        let mut payload = vec![b'a'; MAX_IPC_LINE_BYTES + 128];
        payload.push(b'\n');
        payload.extend_from_slice(
            br#"{"event":"property-change","name":"playback-time","data":42.5}"#,
        );
        payload.extend_from_slice(b"\r\n");
        payload.extend_from_slice(br#"{"event":"end-file","reason":"eof"}"#);

        let mut reader = BufReader::new(Cursor::new(payload));
        let mut line = String::new();

        assert_eq!(
            read_bounded_line(&mut reader, &mut line, MAX_IPC_LINE_BYTES)
                .await
                .expect("oversized line should not error"),
            BoundedLine::Oversized
        );
        assert!(line.is_empty());

        assert_eq!(
            read_bounded_line(&mut reader, &mut line, MAX_IPC_LINE_BYTES)
                .await
                .expect("line after oversized line"),
            BoundedLine::Line
        );
        assert_eq!(parse_event(&line), Some(MpvEvent::Position(42.5)));

        assert_eq!(
            read_bounded_line(&mut reader, &mut line, MAX_IPC_LINE_BYTES)
                .await
                .expect("final unterminated line"),
            BoundedLine::Line
        );
        assert_eq!(parse_event(&line), Some(MpvEvent::Ended));

        assert_eq!(
            read_bounded_line(&mut reader, &mut line, MAX_IPC_LINE_BYTES)
                .await
                .expect("eof"),
            BoundedLine::Eof
        );
    });
}

#[test]
fn read_bounded_line_accepts_exact_limit_and_rejects_unterminated_runaway() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("current-thread tokio runtime");
    rt.block_on(async {
        let mut exact = vec![b'x'; 64];
        exact.push(b'\n');
        let mut reader = BufReader::new(Cursor::new(exact));
        let mut line = String::new();
        assert_eq!(
            read_bounded_line(&mut reader, &mut line, 64)
                .await
                .expect("exact limit line"),
            BoundedLine::Line
        );
        assert_eq!(line.len(), 64);

        let runaway = vec![b'z'; MAX_IPC_DISCARD_BYTES + 1024];
        let mut runaway_reader = BufReader::new(Cursor::new(runaway));
        let err = read_bounded_line(&mut runaway_reader, &mut line, MAX_IPC_LINE_BYTES)
            .await
            .expect_err("unterminated runaway stream must error");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    });
}
