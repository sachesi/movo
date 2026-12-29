use super::cdn;
use super::models::{StoryboardCue, StreamBundle, StreamEntry, SubtitleTrack, Translator};
use super::session::RezkaSession;
use crate::error::{ClientError, ErrorKind};
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::Duration;

/// Marks the start of a noise run inside an encoded stream list.
const NOISE_MARKER: &str = "//_//";

/// Every noise run is two or three characters long, and base64 spells both
/// lengths in exactly four characters, so one fixed window matches them all.
const NOISE_WIDTH: usize = 4;

/// Sorted 4-byte base64 spellings of every noise run the site emits.
static NOISE_WINDOWS: LazyLock<Vec<u32>> = LazyLock::new(|| {
    const RUN_CHARS: [u8; 5] = *b"@#!^$";
    let mut spellings = Vec::with_capacity(RUN_CHARS.len().pow(2) + RUN_CHARS.len().pow(3));
    for &first in &RUN_CHARS {
        for &second in &RUN_CHARS {
            if let Some(word) = noise_word(&[first, second]) {
                spellings.push(word);
            }
            for &third in &RUN_CHARS {
                if let Some(word) = noise_word(&[first, second, third]) {
                    spellings.push(word);
                }
            }
        }
    }
    spellings.sort_unstable();
    spellings.dedup();
    spellings
});

fn noise_word(run: &[u8]) -> Option<u32> {
    let bytes: [u8; NOISE_WIDTH] = BASE64_STANDARD.encode(run).into_bytes().try_into().ok()?;
    Some(u32::from_ne_bytes(bytes))
}

#[inline]
fn is_noise_window(bytes: &[u8], at: usize) -> bool {
    // Base64 of `@#!^$` always begins with I, J, Q, or X.
    if !matches!(bytes[at], b'I' | b'J' | b'Q' | b'X') || at + NOISE_WIDTH > bytes.len() {
        return false;
    }
    let word = u32::from_ne_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    NOISE_WINDOWS.binary_search(&word).is_ok()
}

pub async fn fetch_movie_stream(
    session: &RezkaSession,
    post_id: i64,
    translator: &Translator,
) -> Result<StreamBundle, ClientError> {
    fetch_movie_stream_with_options(session, post_id, translator, true).await
}

pub async fn fetch_movie_stream_with_options(
    session: &RezkaSession,
    post_id: i64,
    translator: &Translator,
    include_storyboard: bool,
) -> Result<StreamBundle, ClientError> {
    let tr_id = if translator.id <= 0 {
        238
    } else {
        translator.id
    };
    let post_id_str = post_id.to_string();
    let tr_id_str = tr_id.to_string();
    let is_camrip = if translator.is_camrip { "1" } else { "0" };
    let is_ads = if translator.has_ads { "1" } else { "0" };
    let is_director = if translator.is_director_cut { "1" } else { "0" };
    let form_data = [
        ("id", post_id_str.as_str()),
        ("translator_id", tr_id_str.as_str()),
        ("is_camrip", is_camrip),
        ("is_ads", is_ads),
        ("is_director", is_director),
        ("action", "get_movie"),
    ];

    let json_resp = session
        .post_ajax("ajax/get_cdn_series/", &form_data)
        .await?;
    let mut bundle = parse_stream_json(&json_resp, post_id, tr_id, None, None)?;
    finalize_bundle(session, &mut bundle, include_storyboard).await;
    Ok(bundle)
}

pub async fn fetch_episode_stream(
    session: &RezkaSession,
    post_id: i64,
    translator_id: i64,
    season: i64,
    episode: i64,
) -> Result<StreamBundle, ClientError> {
    fetch_episode_stream_with_options(session, post_id, translator_id, season, episode, true).await
}

pub async fn fetch_episode_stream_with_options(
    session: &RezkaSession,
    post_id: i64,
    translator_id: i64,
    season: i64,
    episode: i64,
    include_storyboard: bool,
) -> Result<StreamBundle, ClientError> {
    let tr_id = if translator_id <= 0 {
        238
    } else {
        translator_id
    };
    let post_id_str = post_id.to_string();
    let tr_id_str = tr_id.to_string();
    let season_str = season.to_string();
    let episode_str = episode.to_string();

    let form_data = [
        ("id", post_id_str.as_str()),
        ("translator_id", tr_id_str.as_str()),
        ("season", season_str.as_str()),
        ("episode", episode_str.as_str()),
        ("action", "get_stream"),
    ];

    let json_resp = session
        .post_ajax("ajax/get_cdn_series/", &form_data)
        .await?;
    let mut bundle = parse_stream_json(&json_resp, post_id, tr_id, Some(season), Some(episode))?;
    finalize_bundle(session, &mut bundle, include_storyboard).await;
    Ok(bundle)
}

async fn finalize_bundle(
    session: &RezkaSession,
    bundle: &mut StreamBundle,
    include_storyboard: bool,
) {
    absolutize_storyboard(session, bundle);
    if include_storyboard {
        let storyboard_url = bundle.storyboard_url.clone();
        let (_, storyboard) = tokio::join!(
            cdn::prefer_reachable(session, bundle),
            fetch_storyboard_cues(session, storyboard_url.as_deref()),
        );
        bundle.storyboard = storyboard;
    } else {
        cdn::prefer_reachable(session, bundle).await;
    }
}

pub async fn fetch_storyboard(session: &RezkaSession, url: &str) -> Vec<StoryboardCue> {
    let resolved = session.resolve_url(url);
    fetch_storyboard_cues(session, Some(resolved.as_str())).await
}

pub fn parse_stream_json(
    json_str: &str,
    post_id: i64,
    translator_id: i64,
    season: Option<i64>,
    episode: Option<i64>,
) -> Result<StreamBundle, ClientError> {
    let parsed: Value = serde_json::from_str(json_str).map_err(|e| {
        ClientError::new(
            ErrorKind::Provider,
            format!("Failed to parse stream JSON: {}", e),
        )
    })?;

    if !parsed
        .get("success")
        .and_then(|s| s.as_bool())
        .unwrap_or(false)
    {
        let msg = parsed
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("Unknown error");
        return Err(ClientError::new(
            ErrorKind::Other,
            format!("Stream request failed: {}", msg),
        ));
    }

    // If the response contains a `streams` object (some mirrors return the
    // already-split variant), prefer it over the encoded `url` field.
    let decoded_str = match parsed.get("streams") {
        Some(Value::Object(streams_map)) => {
            // Rebuild the "url" format: [quality]url,...
            let mut parts = Vec::new();
            for (q, url_v) in streams_map {
                if let Some(url) = url_v.as_str() {
                    parts.push(format!("[{}]{}", q, url));
                }
            }
            if parts.is_empty() {
                decoded_url(&parsed)?
            } else {
                parts.join(",")
            }
        }
        _ => decoded_url(&parsed)?,
    };
    let streams = parse_stream_entries(&decoded_str);

    let mut subtitles = Vec::new();
    if let Some(Value::String(sub_str)) = parsed.get("subtitle") {
        // Subtitles arrive as three fields: subtitle, subtitle_def and
        // subtitle_lns.
        let default_code = parsed
            .get("subtitle_def")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_default();
        let lns = parsed
            .get("subtitle_lns")
            .and_then(|v| v.as_object())
            .map(|m| {
                m.iter()
                    .filter_map(|(k, v)| v.as_str().map(|lang| (k.clone(), lang.to_string())))
                    .collect::<HashMap<String, String>>()
            })
            .unwrap_or_default();
        subtitles = parse_subtitles_with_meta(sub_str, &default_code, &lns);
    }

    Ok(StreamBundle {
        id: post_id,
        translator_id,
        season,
        episode,
        streams,
        subtitles,
        storyboard_url: parsed
            .get("thumbnails")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        storyboard: Vec::new(),
        user_agent: String::new(),
        referer: String::new(),
    })
}

fn absolutize_storyboard(session: &RezkaSession, bundle: &mut StreamBundle) {
    let Some(path) = bundle.storyboard_url.as_ref() else {
        return;
    };
    if !path.starts_with("http://") && !path.starts_with("https://") {
        bundle.storyboard_url = Some(format!(
            "{}/{}",
            session.base_url().trim_end_matches('/'),
            path.trim_start_matches('/')
        ));
    }
}

/// Previews on the seek bar are optional and playback waits for them, so a slow
/// request gives up long before the session's own timeout and retries would.
const STORYBOARD_TIME_LIMIT: Duration = Duration::from_secs(4);

async fn fetch_storyboard_cues(session: &RezkaSession, url: Option<&str>) -> Vec<StoryboardCue> {
    let Some(url) = url else {
        return Vec::new();
    };
    if let Ok(Ok(vtt)) = tokio::time::timeout(STORYBOARD_TIME_LIMIT, session.get_html(url)).await {
        parse_storyboard(&vtt, url)
    } else {
        Vec::new()
    }
}

fn parse_storyboard(vtt: &str, source_url: &str) -> Vec<StoryboardCue> {
    let source = url::Url::parse(source_url).ok();
    let mut cues = Vec::with_capacity(vtt.len() / 64);
    let mut lines = vtt.lines().map(str::trim);
    let mut prev = match lines.next() {
        Some(line) => line,
        None => return cues,
    };
    let mut last_image: Option<&str> = None;
    let mut last_url = String::new();
    while let Some(next) = lines.next() {
        if let Some((start, end)) = prev.split_once(" --> ") {
            let end_token = end.split_whitespace().next().unwrap_or("");
            if let (Some(start_ms), Some(end_ms)) =
                (parse_timestamp(start.trim()), parse_timestamp(end_token))
            {
                if !next.is_empty() && !next.contains(" --> ") {
                    let (image, fragment) = next.split_once('#').unwrap_or((next, ""));
                    if last_image != Some(image) {
                        last_url = if image.starts_with("http://") || image.starts_with("https://")
                        {
                            image.to_string()
                        } else {
                            source
                                .as_ref()
                                .and_then(|base| base.join(image).ok())
                                .map(String::from)
                                .unwrap_or_else(|| image.to_string())
                        };
                        last_image = Some(image);
                    }
                    let (x, y, width, height) = parse_xywh(fragment).unwrap_or((0, 0, 150, 75));
                    cues.push(StoryboardCue {
                        start_ms,
                        end_ms,
                        image_url: last_url.clone(),
                        x,
                        y,
                        width,
                        height,
                    });
                    // `next` was consumed as the cue payload, so skip checking it as a timing line.
                    match lines.next() {
                        Some(after) => {
                            prev = after;
                            continue;
                        }
                        None => break,
                    }
                }
            }
        }
        prev = next;
    }
    cues
}

fn parse_xywh(fragment: &str) -> Option<(u32, u32, u32, u32)> {
    let mut parts = fragment.strip_prefix("xywh=")?.split(',');
    let x = parts.next()?.parse().ok()?;
    let y = parts.next()?.parse().ok()?;
    let w = parts.next()?.parse().ok()?;
    let h = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((x, y, w, h))
}

fn parse_timestamp(value: &str) -> Option<u64> {
    let mut parts = value.split(':');
    let first = parts.next()?;
    let second = parts.next()?;
    let (hours, minutes, sec_part) = match (parts.next(), parts.next()) {
        (None, _) => (0u64, first.parse::<u64>().ok()?, second),
        (Some(third), None) => (
            first.parse::<u64>().ok()?,
            second.parse::<u64>().ok()?,
            third,
        ),
        (Some(_), Some(_)) => return None,
    };
    let (whole_secs, frac_ms) = match sec_part.split_once(['.', ',']) {
        Some((secs, frac)) => {
            if frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let whole = secs.parse::<u64>().ok()?;
            let ms = if frac.len() == 3 {
                frac.parse::<u64>().ok()?
            } else {
                let bytes = frac.as_bytes();
                let d0 = u64::from(bytes[0] - b'0');
                let d1 = bytes.get(1).map_or(0, |b| u64::from(b - b'0'));
                let d2 = bytes.get(2).map_or(0, |b| u64::from(b - b'0'));
                d0 * 100 + d1 * 10 + d2
            };
            (whole, ms)
        }
        None => (sec_part.parse::<u64>().ok()?, 0),
    };
    hours
        .checked_mul(3_600_000)?
        .checked_add(minutes.checked_mul(60_000)?)?
        .checked_add(whole_secs.checked_mul(1_000)?)?
        .checked_add(frac_ms)
}

fn decoded_url(parsed: &Value) -> Result<String, ClientError> {
    parsed
        .get("url")
        .and_then(Value::as_str)
        .map(decrypt_streams)
        .ok_or_else(|| {
            ClientError::new(
                ErrorKind::Other,
                "No stream URL found (may be restricted or require login)",
            )
        })
}

/// Decodes the obfuscated stream list the player endpoint returns.
///
/// The payload is base64 with noise stitched into it: a `//_//` marker
/// followed by the base64 spelling of a short run of `@#!^$`. Dropping the
/// markers and the noise leaves the original base64, which may have lost
/// its padding on the way.
fn decrypt_streams(encrypted: &str) -> String {
    let Some(payload) = encrypted.strip_prefix('#') else {
        return encrypted.to_string();
    };
    // One marker character follows the `#` and is not part of the payload.
    let mut payload = payload.chars();
    payload.next();

    let mut cleaned = Vec::with_capacity(encrypted.len());
    for segment in payload.as_str().split(NOISE_MARKER) {
        let bytes = segment.as_bytes();
        let mut at = 0;
        let mut run_start = 0;
        while at < bytes.len() {
            if is_noise_window(bytes, at) {
                if run_start < at {
                    cleaned.extend_from_slice(&bytes[run_start..at]);
                }
                at += NOISE_WIDTH;
                run_start = at;
                continue;
            }
            if bytes[at].is_ascii_whitespace() {
                if run_start < at {
                    cleaned.extend_from_slice(&bytes[run_start..at]);
                }
                at += 1;
                run_start = at;
                continue;
            }
            at += 1;
        }
        if run_start < bytes.len() {
            cleaned.extend_from_slice(&bytes[run_start..]);
        }
    }

    while cleaned.len() % 4 != 0 {
        cleaned.push(b'=');
    }
    match BASE64_STANDARD.decode(&cleaned) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            log::warn!("Base64 decode failed for stream: {}", error);
            String::from_utf8_lossy(&cleaned).into_owned()
        }
    }
}

pub fn parse_stream_entries(decoded: &str) -> Vec<StreamEntry> {
    // Preserve server order: the first URL is primary, the rest are fallbacks.
    let mut entries = Vec::new();
    let mut primary_urls = std::collections::HashSet::new();

    for chunk in decoded.split(',') {
        let chunk = chunk.trim();
        if chunk.is_empty() {
            continue;
        }

        // The closing bracket has to follow the opening one; a chunk that
        // spells them the other way round would slice a reversed range.
        let end = chunk.find(']');
        let raw_q = match (chunk.find('['), end) {
            (Some(start), Some(end)) if start < end => &chunk[start + 1..end],
            _ => "Unknown",
        };
        let url_part = match end {
            Some(end) => &chunk[end + 1..],
            None => chunk,
        };

        let mut url_iter = url_part
            .split(" or ")
            .map(str::trim)
            .filter(|url| !url.is_empty());
        let Some(first_url) = url_iter.next() else {
            continue;
        };
        if !primary_urls.insert(first_url) {
            continue;
        }

        let quality = clean_quality_label(raw_q);
        let is_premium = chunk.contains("pjs-prem-quality")
            || raw_q.contains("Ultra")
            || raw_q.contains("4K")
            || raw_q.contains("2160")
            || raw_q.contains("1440")
            || raw_q.contains("2K")
            || quality.contains("Ultra")
            || quality.contains("4K");

        let mut urls = Vec::with_capacity(2);
        urls.push(first_url.to_owned());
        urls.extend(url_iter.map(ToOwned::to_owned));
        let urls = cdn::with_mirrors(urls);

        entries.push(StreamEntry {
            quality,
            is_premium,
            urls,
        });
    }

    // Sort descending by quality priority
    entries.sort_by_key(|entry| std::cmp::Reverse(quality_rank(&entry.quality)));

    entries
}

fn strip_html_tags(raw: &str) -> Cow<'_, str> {
    if !raw.contains('<') {
        return Cow::Borrowed(raw.trim());
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('>') {
            rest = &after_open[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    let trimmed_end = out.trim_end().len();
    out.truncate(trimmed_end);
    let trimmed_start = out.len() - out.trim_start().len();
    if trimmed_start > 0 {
        out.drain(..trimmed_start);
    }
    Cow::Owned(out)
}

fn clean_quality_label(raw: &str) -> String {
    let cleaned = strip_html_tags(raw);
    let text = cleaned.as_ref();
    if text.is_empty() {
        raw.to_string()
    } else if text.contains("2160") || text.contains("4K") {
        "4K (2160p)".to_string()
    } else if text.contains("1440") || text.contains("2K") {
        "2K (1440p)".to_string()
    } else if text.contains("1080p Ultra") || (text.contains("1080") && text.contains("Ultra")) {
        "1080p Ultra".to_string()
    } else if text.contains("1080") {
        "1080p".to_string()
    } else if text.contains("720") {
        "720p".to_string()
    } else if text.contains("480") {
        "480p".to_string()
    } else if text.contains("360") {
        "360p".to_string()
    } else {
        cleaned.into_owned()
    }
}

pub fn parse_subtitles(raw_sub: &str) -> Vec<SubtitleTrack> {
    parse_subtitles_with_meta(raw_sub, "", &HashMap::new())
}

/// Parses `subtitle` string plus the `subtitle_def` default language code and
/// `subtitle_lns` name→language-code map.
pub fn parse_subtitles_with_meta(
    raw_sub: &str,
    default_code: &str,
    lns: &HashMap<String, String>,
) -> Vec<SubtitleTrack> {
    let mut tracks = Vec::new();
    for chunk in raw_sub.split(',') {
        let chunk = chunk.trim();
        if chunk.is_empty() {
            continue;
        }
        if let (Some(start), Some(end)) = (chunk.find('['), chunk.find(']')) {
            if start >= end {
                continue;
            }
            let name = chunk[start + 1..end].trim();
            let url = chunk[end + 1..].trim();
            if name.is_empty() || url.is_empty() {
                continue;
            }
            // subtitle_lns carries proper language codes, so it wins over the raw
            // names; the subtitle_def code marks the default track.
            let language_code = lns.get(name).cloned();
            let is_default =
                !default_code.is_empty() && (language_code.as_deref() == Some(default_code));
            tracks.push(SubtitleTrack {
                title: map_subtitle_code_to_label(name),
                code: name.to_owned(),
                url: url.to_owned(),
                language_code,
                is_default,
            });
        }
    }
    tracks
}

fn map_subtitle_code_to_label(code: &str) -> String {
    match code {
        "rus" | "ru" => return "Русские".to_string(),
        "eng" | "en" => return "English".to_string(),
        "ukr" | "ua" => return "Українські".to_string(),
        "ger" | "de" => return "Deutsch".to_string(),
        "fre" | "fr" => return "Français".to_string(),
        "spa" | "es" => return "Español".to_string(),
        _ => {}
    }
    match code.to_lowercase().as_str() {
        "rus" | "ru" => "Русские".to_string(),
        "eng" | "en" => "English".to_string(),
        "ukr" | "ua" => "Українські".to_string(),
        "ger" | "de" => "Deutsch".to_string(),
        "fre" | "fr" => "Français".to_string(),
        "spa" | "es" => "Español".to_string(),
        _ => code.to_uppercase(),
    }
}
fn quality_rank(quality: &str) -> u32 {
    if quality.contains("2160") || quality.contains("4K") {
        60
    } else if quality.contains("1440") || quality.contains("2K") {
        50
    } else if quality.contains("1080p Ultra") || quality.contains("Ultra") {
        45
    } else if quality.contains("1080") {
        40
    } else if quality.contains("720") {
        30
    } else if quality.contains("480") {
        20
    } else if quality.contains("360") {
        10
    } else {
        0
    }
}

#[cfg(test)]
mod tests;
