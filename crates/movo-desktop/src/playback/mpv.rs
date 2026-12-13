use super::{PlayRequest, PlaybackEvent};
use crate::i18n::tr;
use crate::runtime::Account;
use movo_core::client::models::{MediaDetails, SubtitleTrack};
use movo_core::storage::history::{WatchHistory, WatchHistoryEntry};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

static LAUNCH_ID: AtomicU64 = AtomicU64::new(0);
const SAVE_INTERVAL: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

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
    process.arg(&request.url);
    spawn_reaped(process)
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

async fn monitor_lines(
    reader: tokio::net::unix::OwnedReadHalf,
    history: &HistorySeed,
    mut position: f64,
    mut duration: f64,
) -> PlaybackEvent {
    let mut lines = BufReader::new(reader).lines();
    let mut last_saved = Instant::now();
    while let Ok(Some(line)) = lines.next_line().await {
        match parse_event(&line) {
            Some(MpvEvent::Position(value)) => position = value.max(0.0),
            Some(MpvEvent::Duration(value)) => duration = value.max(0.0),
            Some(MpvEvent::Ended) => {
                let end_pos = if duration > 0.0 { duration } else { position };
                return match persist(history.clone(), end_pos, duration).await {
                    Ok(()) => PlaybackEvent::Ended(history.clone()),
                    Err(error) => PlaybackEvent::TrackingLost(history.clone(), error),
                };
            }
            Some(MpvEvent::Failed(error)) => {
                return match persist(history.clone(), position, duration).await {
                    Ok(()) => PlaybackEvent::Failed(
                        history.clone(),
                        tr!("play-mpv-failed", error = error.as_str()),
                    ),
                    Err(save_error) => PlaybackEvent::TrackingLost(history.clone(), save_error),
                };
            }
            None => {}
        }
        if last_saved.elapsed() >= SAVE_INTERVAL {
            if let Err(error) = persist(history.clone(), position, duration).await {
                return PlaybackEvent::TrackingLost(history.clone(), error);
            }
            last_saved = Instant::now();
        }
    }
    match persist(history.clone(), position, duration).await {
        Ok(()) => PlaybackEvent::Closed(history.clone()),
        Err(error) => PlaybackEvent::TrackingLost(history.clone(), error),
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

pub async fn persist(history: HistorySeed, position: f64, duration: f64) -> Result<(), String> {
    tokio::task::spawn_blocking(move || persist_blocking(&history, position, duration))
        .await
        .unwrap_or_else(|_| Err(tr!("play-save-stopped")))
}

pub fn persist_blocking(history: &HistorySeed, position: f64, duration: f64) -> Result<(), String> {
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
}

#[cfg(test)]
mod tests {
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
}
