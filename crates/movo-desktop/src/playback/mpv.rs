use super::{PlayRequest, PlaybackEvent};
use crate::error::PlaybackError;
use crate::i18n::tr;
use crate::runtime::Account;
use movo_core::client::models::{MediaDetails, SubtitleTrack};
use movo_core::storage::history::{WatchHistory, WatchHistoryEntry};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

static LAUNCH_ID: AtomicU64 = AtomicU64::new(0);
const SAVE_INTERVAL: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Bounds a single mpv IPC JSON line so a malformed peer cannot grow memory
/// without limit; normal property-change and end-file events are under 1 KiB.
const MAX_IPC_LINE_BYTES: usize = 64 * 1024;
/// Caps how much of an unterminated oversized IPC stream is drained before
/// disconnecting, preventing an endless no-newline stream from spinning.
const MAX_IPC_DISCARD_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct HistorySeed {
    pub details: MediaDetails,
    pub translator_id: i64,
    pub season: Option<i64>,
    pub episode: Option<i64>,
    pub account: Account,
}

impl HistorySeed {
    pub fn from_request(request: &PlayRequest, account: Account) -> Self {
        Self {
            details: request.details.clone(),
            translator_id: request.translator_id,
            season: request.season,
            episode: request.episode,
            account,
        }
    }

    pub fn into_request(&self) -> PlayRequest {
        PlayRequest {
            details: self.details.clone(),
            translator_id: self.translator_id,
            season: self.season,
            episode: self.episode,
        }
    }
}

#[derive(Clone, Debug)]
pub struct LaunchRequest {
    pub url: String,
    pub subtitle: Option<SubtitleTrack>,
    pub title: String,
    pub user_agent: String,
    pub referer: String,
    pub start_secs: f64,
    pub duration_secs: f64,
    pub history: HistorySeed,
}

pub fn valid_media_url(value: &str) -> bool {
    reqwest::Url::parse(value)
        .map(|url| matches!(url.scheme(), "http" | "https"))
        .unwrap_or(false)
        && !value.contains(['\r', '\n'])
}

pub fn runtime_socket_path() -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    let dir = PathBuf::from(dir);
    if !dir.is_dir() {
        return None;
    }
    let id = LAUNCH_ID.fetch_add(1, Ordering::Relaxed);
    Some(dir.join(format!("movo-mpv-{}-{id}.sock", std::process::id())))
}

pub fn spawn_mpv(command: &str, request: &LaunchRequest, socket: &Path) -> std::io::Result<()> {
    spawn_reaped(mpv_command(command, request, Some(socket)))
}

pub fn spawn_mpv_untracked(command: &str, request: &LaunchRequest) -> std::io::Result<()> {
    spawn_reaped(mpv_command(command, request, None))
}

pub fn spawn_vlc(command: &str, request: &LaunchRequest) -> std::io::Result<()> {
    spawn_reaped(vlc_command(command, request))
}

/// Every option precedes `--`, otherwise the player reads a URL starting with `-` as a flag.
fn vlc_command(command: &str, request: &LaunchRequest) -> Command {
    let mut process = Command::new(command);
    process.arg(format!("--meta-title={}", request.title));
    if request.start_secs > 1.0 {
        process.arg(format!("--start-time={:.3}", request.start_secs));
    }
    if let Some(subtitle) = &request.subtitle
        && valid_media_url(&subtitle.url)
    {
        process.arg(format!("--sub-file={}", subtitle.url));
    }
    process.arg("--");
    process.arg(&request.url);
    process
}

pub fn spawn_custom(command: &str, url: &str) -> std::io::Result<()> {
    let mut process = Command::new(command);
    process.arg(url);
    spawn_reaped(process)
}

/// Reap the child process in a background thread so exited players never stay
/// behind as zombies while the app runs.
pub fn spawn_reaped(mut process: Command) -> std::io::Result<()> {
    let mut child = process.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Every option precedes `--`, otherwise mpv reads a URL starting with `-` as a flag.
fn mpv_command(command: &str, request: &LaunchRequest, socket: Option<&Path>) -> Command {
    let mut process = Command::new(command);
    process.arg(format!("--title={}", request.title));
    if !request.referer.is_empty() {
        process.arg(format!("--referrer={}", request.referer));
    }
    if !request.user_agent.is_empty() {
        process.arg(format!("--user-agent={}", request.user_agent));
    }
    if request.start_secs > 1.0 {
        process.arg(format!("--start={:.3}", request.start_secs));
    }
    if let Some(subtitle) = &request.subtitle
        && valid_media_url(&subtitle.url)
    {
        process.arg(format!("--sub-file={}", subtitle.url));
    }
    if let Some(socket) = socket {
        process.arg(format!("--input-ipc-server={}", socket.display()));
    }
    process.arg("--");
    process.arg(&request.url);
    process
}

pub async fn monitor(
    socket: PathBuf,
    history: HistorySeed,
    position: f64,
    duration: f64,
    emit: impl Fn(PlaybackEvent) + Send + 'static,
) {
    let Some(stream) = connect_ipc(&socket).await else {
        emit(PlaybackEvent::TrackingLost(history, tr!("play-mpv-no-ipc")));
        let _ = std::fs::remove_file(&socket);
        return;
    };
    let (reader, mut writer) = stream.into_split();
    let observe = concat!(
        "{\"command\":[\"observe_property\",1,\"playback-time\"]}\n",
        "{\"command\":[\"observe_property\",2,\"duration\"]}\n"
    );
    if writer.write_all(observe.as_bytes()).await.is_err() {
        emit(PlaybackEvent::TrackingLost(
            history,
            tr!("play-mpv-no-track"),
        ));
        let _ = std::fs::remove_file(&socket);
        return;
    }

    let final_event = monitor_lines(reader, &history, position, duration).await;
    emit(final_event);
    let _ = std::fs::remove_file(&socket);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoundedLine {
    Line,
    Oversized,
    Eof,
}

async fn read_bounded_line<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    out: &mut String,
    max_bytes: usize,
) -> std::io::Result<BoundedLine> {
    out.clear();
    let mut bytes = Vec::new();
    let mut exceeded = false;
    let mut discarded = 0usize;
    loop {
        let chunk = reader.fill_buf().await?;
        if chunk.is_empty() {
            if exceeded {
                return Ok(BoundedLine::Oversized);
            }
            if bytes.is_empty() {
                return Ok(BoundedLine::Eof);
            }
            return finish_utf8_line(bytes, out);
        }
        if let Some(newline_pos) = chunk.iter().position(|&b| b == b'\n') {
            let line_part = chunk[..newline_pos]
                .strip_suffix(b"\r")
                .unwrap_or(&chunk[..newline_pos]);
            if !exceeded && bytes.len().saturating_add(line_part.len()) <= max_bytes {
                bytes.extend_from_slice(line_part);
            } else {
                exceeded = true;
            }
            reader.consume(newline_pos + 1);
            if exceeded {
                return Ok(BoundedLine::Oversized);
            }
            return finish_utf8_line(bytes, out);
        }
        let chunk_len = chunk.len();
        if !exceeded && bytes.len().saturating_add(chunk_len) <= max_bytes {
            bytes.extend_from_slice(chunk);
        } else {
            if !exceeded {
                discarded = bytes.len();
                bytes.clear();
                bytes.shrink_to_fit();
                exceeded = true;
            }
            discarded = discarded.saturating_add(chunk_len);
        }
        reader.consume(chunk_len);
        if exceeded && discarded > MAX_IPC_DISCARD_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("mpv IPC line exceeded {MAX_IPC_DISCARD_BYTES} bytes without newline"),
            ));
        }
    }
}

fn finish_utf8_line(mut bytes: Vec<u8>, out: &mut String) -> std::io::Result<BoundedLine> {
    if bytes.last() == Some(&b'\r') {
        bytes.pop();
    }
    *out = String::from_utf8(bytes)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    Ok(BoundedLine::Line)
}

async fn monitor_lines<R: AsyncRead + Unpin>(
    reader: R,
    history: &HistorySeed,
    mut position: f64,
    mut duration: f64,
) -> PlaybackEvent {
    let mut reader = BufReader::new(reader);
    let mut line = String::new();
    let mut last_saved = Instant::now();
    loop {
        match read_bounded_line(&mut reader, &mut line, MAX_IPC_LINE_BYTES).await {
            Ok(BoundedLine::Eof) => break,
            Err(error) => {
                tracing::warn!("Stopping mpv IPC monitor: {error}");
                break;
            }
            Ok(BoundedLine::Oversized) => {
                tracing::warn!("Ignoring mpv IPC line exceeding {MAX_IPC_LINE_BYTES} bytes");
                continue;
            }
            Ok(BoundedLine::Line) => {}
        }
        match parse_event(&line) {
            Some(MpvEvent::Position(value)) => position = value.max(0.0),
            Some(MpvEvent::Duration(value)) => duration = value.max(0.0),
            Some(MpvEvent::Ended) => {
                let end_pos = if duration > 0.0 { duration } else { position };
                return match persist(history.clone(), end_pos, duration).await {
                    Ok(()) => PlaybackEvent::Ended(history.clone()),
                    Err(error) => PlaybackEvent::TrackingLost(history.clone(), error.to_string()),
                };
            }
            Some(MpvEvent::Failed(error)) => {
                return match persist(history.clone(), position, duration).await {
                    Ok(()) => PlaybackEvent::Failed(
                        history.clone(),
                        tr!("play-mpv-failed", error = error.as_str()),
                    ),
                    Err(save_error) => {
                        PlaybackEvent::TrackingLost(history.clone(), save_error.to_string())
                    }
                };
            }
            None => {}
        }
        if last_saved.elapsed() >= SAVE_INTERVAL {
            if let Err(error) = persist(history.clone(), position, duration).await {
                return PlaybackEvent::TrackingLost(history.clone(), error.to_string());
            }
            last_saved = Instant::now();
        }
    }
    match persist(history.clone(), position, duration).await {
        Ok(()) => PlaybackEvent::Closed(history.clone()),
        Err(error) => PlaybackEvent::TrackingLost(history.clone(), error.to_string()),
    }
}

async fn connect_ipc(socket: &Path) -> Option<UnixStream> {
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    loop {
        if let Ok(stream) = UnixStream::connect(socket).await {
            return Some(stream);
        }
        if Instant::now() >= deadline {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[derive(Debug, PartialEq)]
enum MpvEvent {
    Position(f64),
    Duration(f64),
    Ended,
    Failed(String),
}

fn parse_event(line: &str) -> Option<MpvEvent> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    match value.get("event")?.as_str()? {
        "property-change" => {
            let data = value.get("data")?.as_f64()?;
            match value.get("name")?.as_str()? {
                "playback-time" => Some(MpvEvent::Position(data)),
                "duration" => Some(MpvEvent::Duration(data)),
                _ => None,
            }
        }
        "end-file" => match value.get("reason").and_then(|reason| reason.as_str()) {
            Some("eof") => Some(MpvEvent::Ended),
            Some("error") => Some(MpvEvent::Failed(
                value
                    .get("file_error")
                    .and_then(|error| error.as_str())
                    .map(str::to_owned)
                    .unwrap_or_else(|| tr!("play-unknown-error")),
            )),
            _ => None,
        },
        _ => None,
    }
}

pub async fn persist(
    history: HistorySeed,
    position: f64,
    duration: f64,
) -> Result<(), PlaybackError> {
    tokio::task::spawn_blocking(move || persist_blocking(&history, position, duration))
        .await
        .unwrap_or(Err(PlaybackError::SaveStopped))
}

pub fn persist_blocking(
    history: &HistorySeed,
    position: f64,
    duration: f64,
) -> Result<(), PlaybackError> {
    let episode_title = history
        .season
        .zip(history.episode)
        .and_then(|(season_id, ep_id)| {
            history
                .details
                .seasons
                .iter()
                .find(|s| s.id == season_id)
                .and_then(|s| s.episodes.iter().find(|e| e.id == ep_id))
                .map(|e| e.title.clone())
        });
    let translator_name = history
        .details
        .translators
        .iter()
        .find(|t| t.id == history.translator_id)
        .map(|t| t.name.clone());
    WatchHistory::update_entry_for(
        &history.account.user_id,
        WatchHistoryEntry {
            media_id: history.details.id,
            title: history.details.title.clone(),
            orig_title: history.details.orig_title.clone(),
            url: history.details.url.clone(),
            poster_url: history.details.poster_url.clone(),
            media_type: history.details.media_type,
            season: history.season,
            episode: history.episode,
            episode_title,
            translator_id: Some(history.translator_id),
            translator_name,
            position_secs: position,
            duration_secs: duration,
            updated_at: movo_core::storage::history::now_utc(),
        },
    )
    .map_err(PlaybackError::from)
}

#[cfg(test)]
mod tests;
