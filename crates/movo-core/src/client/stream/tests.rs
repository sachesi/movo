use super::{decrypt_streams, parse_storyboard};
use super::{BASE64_STANDARD, NOISE_MARKER};
use base64::Engine;

/// Rebuilds a payload the way the site does: base64, cut into pieces, with
/// a marker and a run of `@#!^$` wedged into every seam.
fn obfuscate(plain: &str, pieces: usize) -> String {
    let encoded = BASE64_STANDARD.encode(plain).replace('=', "");
    let step = encoded.len().div_ceil(pieces).max(1);
    let runs = ["@@", "#!^", "$$", "^@!", "!!"];

    let mut payload = String::from("#h");
    for (index, piece) in encoded.as_bytes().chunks(step).enumerate() {
        if index > 0 {
            payload.push_str(NOISE_MARKER);
            payload.push_str(&BASE64_STANDARD.encode(runs[index % runs.len()]));
        }
        payload.push_str(std::str::from_utf8(piece).expect("base64 is ASCII"));
    }
    payload
}

#[test]
fn decodes_a_payload_split_by_noise_runs() {
    let plain = "[1080p]https://cdn.example.org/video/master.m3u8 or https://cdn.example.org/video/1080.mp4";
    for pieces in 1..=8 {
        assert_eq!(
            decrypt_streams(&obfuscate(plain, pieces)),
            plain,
            "failed with {pieces} pieces"
        );
    }
}

#[test]
fn decodes_a_payload_whose_padding_was_dropped() {
    // "abcd" encodes to "YWJjZA==": both pad characters are stripped above.
    assert_eq!(decrypt_streams("#hYWJjZA"), "abcd");
}

#[test]
fn returns_a_plain_url_untouched() {
    let url = "https://cdn.example.org/video/1080.mp4";
    assert_eq!(decrypt_streams(url), url);
}

#[test]
fn parses_storyboard_cues_and_resolves_relative_images() {
    let cues = parse_storyboard(
        "WEBVTT\n\n00:00:01.500 --> 00:00:03.000\nsprites/0.jpg#xywh=150,75,150,75\n",
        "https://hdrzk.org/storyboards/video/index.vtt",
    );

    assert_eq!(cues.len(), 1);
    assert_eq!(cues[0].start_ms, 1_500);
    assert_eq!(cues[0].end_ms, 3_000);
    assert_eq!(
        cues[0].image_url,
        "https://hdrzk.org/storyboards/video/sprites/0.jpg"
    );
    assert_eq!(
        (cues[0].x, cues[0].y, cues[0].width, cues[0].height),
        (150, 75, 150, 75)
    );
}

#[test]
fn storyboard_handles_comma_timestamps_short_form_and_skips_malformed_cues() {
    let vtt = "\
WEBVTT

bad --> 00:00:01.000
ignored.jpg#xywh=0,0,10,10

01:02,5 --> 01:05,250 align:start
sprites/1.jpg#xywh=10,20,30,40

00:01:05.250 --> 00:01:08.000
sprites/2.jpg#xywh=bad,data

00:01:08.000 --> 00:01:10.000

00:01:10.000 --> 00:01:12.000
00:01:12.000 --> 00:01:14.000
sprites/3.jpg#xywh=1,2,3,4,5
";
    let cues = parse_storyboard(vtt, "https://hdrzk.org/vtt/index.vtt");
    assert_eq!(cues.len(), 3);
    assert_eq!(cues[0].start_ms, 62_500);
    assert_eq!(cues[0].end_ms, 65_250);
    assert_eq!(
        (cues[0].x, cues[0].y, cues[0].width, cues[0].height),
        (10, 20, 30, 40)
    );
    // Malformed or 5-element xywh falls back to default tile dimensions.
    assert_eq!(
        (cues[1].x, cues[1].y, cues[1].width, cues[1].height),
        (0, 0, 150, 75)
    );
    assert_eq!(
        (cues[2].x, cues[2].y, cues[2].width, cues[2].height),
        (0, 0, 150, 75)
    );
}

#[test]
fn parse_storyboard_large_vtt_throughput() {
    use std::fmt::Write as _;
    use std::time::{Duration, Instant};

    let cue_count = 3_600usize;
    let tiles_per_sheet = 100usize;
    let mut vtt = String::with_capacity(cue_count * 84);
    vtt.push_str("WEBVTT\n\n");
    for idx in 0..cue_count {
        let start_s = idx * 2;
        let end_s = start_s + 2;
        let sheet = idx / tiles_per_sheet;
        let tile = idx % tiles_per_sheet;
        let x = (tile % 10) * 150;
        let y = (tile / 10) * 75;
        let _ = writeln!(
            vtt,
            "{:02}:{:02}:{:02}.000 --> {:02}:{:02}:{:02}.000\nsprites/{sheet}.jpg#xywh={x},{y},150,75\n",
            start_s / 3600,
            (start_s % 3600) / 60,
            start_s % 60,
            end_s / 3600,
            (end_s % 3600) / 60,
            end_s % 60,
        );
    }

    let iterations = 20;
    let start = Instant::now();
    let mut last = Vec::new();
    for _ in 0..iterations {
        last = parse_storyboard(&vtt, "https://hdrzk.org/storyboards/movie/index.vtt");
    }
    let elapsed = start.elapsed();

    assert_eq!(last.len(), cue_count);
    assert_eq!(last[0].start_ms, 0);
    assert_eq!(last[0].end_ms, 2_000);
    assert_eq!(
        last[0].image_url,
        "https://hdrzk.org/storyboards/movie/sprites/0.jpg"
    );
    assert_eq!(
        last[100].image_url,
        "https://hdrzk.org/storyboards/movie/sprites/1.jpg"
    );
    assert_eq!(
        last[cue_count - 1].image_url,
        "https://hdrzk.org/storyboards/movie/sprites/35.jpg"
    );
    assert_eq!(
        (
            last[cue_count - 1].x,
            last[cue_count - 1].y,
            last[cue_count - 1].width,
            last[cue_count - 1].height
        ),
        (1_350, 675, 150, 75)
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "parsing {cue_count}-cue storyboard {iterations} times took {elapsed:?}"
    );
}

#[test]
fn bench_stream_decrypt_and_parse() {
    use super::{parse_stream_entries, parse_subtitles_with_meta};
    use std::collections::HashMap;
    use std::time::Instant;

    let plain = "\
[360p]https://prx-ams.ukrtelcdn.net/s/abc/360.mp4:hls:manifest.m3u8 or https://prx-ams.ukrtelcdn.net/s/abc/360.mp4,\
[480p]https://prx-ams.ukrtelcdn.net/s/abc/480.mp4:hls:manifest.m3u8 or https://prx-ams.ukrtelcdn.net/s/abc/480.mp4,\
[720p]https://prx-ams.ukrtelcdn.net/s/abc/720.mp4:hls:manifest.m3u8 or https://prx-ams.ukrtelcdn.net/s/abc/720.mp4,\
[1080p]https://prx-ams.ukrtelcdn.net/s/abc/1080.mp4:hls:manifest.m3u8 or https://prx-ams.ukrtelcdn.net/s/abc/1080.mp4,\
[1080p Ultra]https://prx-ams.ukrtelcdn.net/s/abc/1080u.mp4:hls:manifest.m3u8 or https://prx-ams.ukrtelcdn.net/s/abc/1080u.mp4,\
[2160p <b>4K</b>]https://prx-ams.ukrtelcdn.net/s/abc/2160.mp4:hls:manifest.m3u8 or https://prx-ams.ukrtelcdn.net/s/abc/2160.mp4";
    let obfuscated = obfuscate(plain, 8);

    let start = Instant::now();
    let mut decoded_len = 0usize;
    for _ in 0..2_000 {
        decoded_len += decrypt_streams(&obfuscated).len();
    }
    let decrypt_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(decoded_len, 2_000 * plain.len());

    let start = Instant::now();
    let mut total_urls = 0usize;
    for _ in 0..1_000 {
        let entries = parse_stream_entries(plain);
        total_urls += entries.iter().map(|e| e.urls.len()).sum::<usize>();
    }
    let parse_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(total_urls, 1_000 * 6 * (2 * super::cdn::HOSTS.len()));

    let raw_sub = "[rus]https://cdn.example/sub/ru.vtt,[eng]https://cdn.example/sub/en.vtt,[ukr]https://cdn.example/sub/ua.vtt,[ger]https://cdn.example/sub/de.vtt,[fre]https://cdn.example/sub/fr.vtt,[spa]https://cdn.example/sub/es.vtt";
    let lns = HashMap::from([
        ("rus".to_string(), "ru".to_string()),
        ("eng".to_string(), "en".to_string()),
        ("ukr".to_string(), "uk".to_string()),
        ("ger".to_string(), "de".to_string()),
        ("fre".to_string(), "fr".to_string()),
        ("spa".to_string(), "es".to_string()),
    ]);
    let start = Instant::now();
    let mut total_tracks = 0usize;
    for _ in 0..2_000 {
        total_tracks += parse_subtitles_with_meta(raw_sub, "ru", &lns).len();
    }
    let sub_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(total_tracks, 2_000 * 6);

    eprintln!("BENCH decrypt_streams_2k: {decrypt_ms:.3} ms");
    eprintln!("BENCH parse_stream_entries_1k: {parse_ms:.3} ms");
    eprintln!("BENCH parse_subtitles_2k: {sub_ms:.3} ms");
}

#[test]
fn bench_parse_storyboard_large() {
    use std::fmt::Write as _;
    use std::time::Instant;

    let cue_count = 3_600usize;
    let mut vtt = String::with_capacity(cue_count * 84);
    vtt.push_str("WEBVTT\n\n");
    for idx in 0..cue_count {
        let start_s = idx * 2;
        let end_s = start_s + 2;
        let sheet = idx / 100;
        let tile = idx % 100;
        let x = (tile % 10) * 150;
        let y = (tile / 10) * 75;
        let _ = writeln!(
            vtt,
            "{:02}:{:02}:{:02}.000 --> {:02}:{:02}:{:02}.000\nsprites/{sheet}.jpg#xywh={x},{y},150,75\n",
            start_s / 3600,
            (start_s % 3600) / 60,
            start_s % 60,
            end_s / 3600,
            (end_s % 3600) / 60,
            end_s % 60,
        );
    }

    let start = Instant::now();
    let mut total_cues = 0usize;
    for _ in 0..40 {
        total_cues += parse_storyboard(&vtt, "https://hdrzk.org/storyboards/movie/index.vtt").len();
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(total_cues, 40 * cue_count);
    eprintln!("BENCH parse_storyboard_3600x40: {elapsed_ms:.3} ms");
}
