use crate::message::Message;
use crate::runtime;
use meridian_toolkit::RemoteSender;
use movo_core::storage::cache::ImageCache;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::sync::Semaphore;

const MAX_PARALLEL_DOWNLOADS: usize = 6;
const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const MAX_IMAGE_SIDE: u32 = 8192;
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:132.0) Gecko/20100101 Firefox/132.0";

#[derive(Debug, Clone)]
enum PosterState {
    Loading,
    Ready(PathBuf),
    Failed,
}

#[derive(Default)]
pub struct PosterStore {
    entries: HashMap<String, PosterState>,
}

impl PosterStore {
    pub fn path(&self, url: &str) -> Option<&PathBuf> {
        match self.entries.get(url) {
            Some(PosterState::Ready(path)) => Some(path),
            _ => None,
        }
    }

    pub fn ensure<'a>(
        &mut self,
        urls: impl IntoIterator<Item = &'a str>,
        remote: &RemoteSender<Message>,
    ) {
        for raw in urls {
            let url = raw.trim();
            if url.is_empty() || self.entries.contains_key(url) {
                continue;
            }
            if !is_http_url(url) {
                self.entries.insert(url.to_owned(), PosterState::Failed);
                continue;
            }
            if let Some(cached) = ImageCache::cached_path(url) {
                self.entries
                    .insert(url.to_owned(), PosterState::Ready(cached));
                continue;
            }
            self.entries.insert(url.to_owned(), PosterState::Loading);
            let url_owned = url.to_owned();
            let remote = remote.clone();
            runtime::runtime().spawn(async move {
                let path = fetch_and_cache(&url_owned).await;
                let _ = remote.send(Message::PosterLoaded {
                    url: url_owned,
                    path,
                });
            });
        }
    }

    pub fn record(&mut self, url: String, path: Option<PathBuf>) {
        let state = match path {
            Some(path) => PosterState::Ready(path),
            None => PosterState::Failed,
        };
        self.entries.insert(url, state);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

fn is_http_url(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

async fn fetch_and_cache(url: &str) -> Option<PathBuf> {
    let _permit = permits().acquire().await.ok()?;
    let bytes = download_bounded(url).await?;
    validate_image_header(&bytes)?;
    let key = url.to_owned();
    tokio::task::spawn_blocking(move || ImageCache::put_path(&key, &bytes))
        .await
        .ok()
        .flatten()
}

async fn download_bounded(url: &str) -> Option<Vec<u8>> {
    let mut response = client()
        .get(url)
        .header("User-Agent", USER_AGENT)
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    if response
        .content_length()
        .is_some_and(|len| len as usize > MAX_IMAGE_BYTES)
    {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len().saturating_add(chunk.len()) > MAX_IMAGE_BYTES {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    (!bytes.is_empty()).then_some(bytes)
}

fn validate_image_header(bytes: &[u8]) -> Option<(u32, u32)> {
    let (width, height) = meridian_picture::dimensions(bytes)?;
    (width > 0 && height > 0 && width <= MAX_IMAGE_SIDE && height <= MAX_IMAGE_SIDE)
        .then_some((width, height))
}

fn permits() -> &'static Semaphore {
    static PERMITS: OnceLock<Semaphore> = OnceLock::new();
    PERMITS.get_or_init(|| Semaphore::new(MAX_PARALLEL_DOWNLOADS))
}

fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap_or_default()
    })
}

#[cfg(test)]
mod tests {
    use super::validate_image_header;

    fn minimal_png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R',
        ];
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
        bytes
    }

    #[test]
    fn refuses_non_images_and_oversized_headers() {
        assert!(validate_image_header(b"<html>blocked</html>").is_none());
        assert!(validate_image_header(&minimal_png(100_000, 100_000)).is_none());
        assert_eq!(
            validate_image_header(&minimal_png(200, 300)),
            Some((200, 300))
        );
    }
}
