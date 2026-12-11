use meridian_desktop::{DesktopEntry, Icon, apps};

#[derive(Debug, Clone)]
pub struct VideoApp {
    pub app_id: String,
    pub name: String,
    pub icon: Option<Icon>,
}

/// Discovers installed desktop applications that declare support for video streams.
pub fn video_applications(stream_url: &str) -> Vec<VideoApp> {
    let target_mime = guess_video_mime(stream_url);
    let mut found: Vec<VideoApp> = apps::all()
        .into_iter()
        .filter(|entry| entry.shows() && supports_video(entry, target_mime))
        .filter(|entry| entry.app_id() != crate::APP_ID)
        .map(|entry| VideoApp {
            app_id: entry.app_id().to_owned(),
            name: entry.name(),
            icon: entry.icon(),
        })
        .collect();
    found.sort_by_key(|app| app.name.to_lowercase());
    found
}

fn guess_video_mime(url: &str) -> &'static str {
    let path = reqwest::Url::parse(url)
        .ok()
        .map(|parsed| parsed.path().to_lowercase())
        .unwrap_or_default();
    if path.ends_with(".m3u8") {
        "application/vnd.apple.mpegurl"
    } else if path.ends_with(".mkv") {
        "video/x-matroska"
    } else if path.ends_with(".webm") {
        "video/webm"
    } else {
        "video/mp4"
    }
}

fn supports_video(entry: &DesktopEntry, target_mime: &str) -> bool {
    entry.mime_types().iter().any(|mime| {
        mime == target_mime
            || mime == "video/mp4"
            || mime == "video/*"
            || mime == "x-scheme-handler/mpv"
    })
}
