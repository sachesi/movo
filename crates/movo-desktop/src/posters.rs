use crate::message::Message;
use crate::runtime;
use meridian_toolkit::RemoteSender;
use movo_core::storage::cache::ImageCache;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::Semaphore;

const MAX_PARALLEL_DOWNLOADS: usize = 6;
const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const MAX_IMAGE_SIDE: u32 = 8192;
const COALESCE_WINDOW: Duration = Duration::from_millis(35);
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:132.0) Gecko/20100101 Firefox/132.0";

#[derive(Debug, Clone, Copy)]
enum PosterState {
    Loading,
    Ready,
    Failed,
}

#[derive(Default)]
struct ReadyInbox {
    batch: Mutex<Vec<(String, Option<PathBuf>)>>,
    scheduled: AtomicBool,
}

pub struct PosterStore {
    entries: HashMap<String, PosterState>,
    ready_paths: Arc<HashMap<String, PathBuf>>,
    inbox: Arc<ReadyInbox>,
}

impl Default for PosterStore {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            ready_paths: Arc::new(HashMap::new()),
            inbox: Arc::new(ReadyInbox::default()),
        }
    }
}

impl PosterStore {
    pub fn path(&self, url: &str) -> Option<&PathBuf> {
        self.ready_paths.get(url)
    }

    pub fn ready_paths(&self) -> &Arc<HashMap<String, PathBuf>> {
        &self.ready_paths
    }

    pub fn ensure<'a>(
        &mut self,
        urls: impl IntoIterator<Item = &'a str>,
        remote: &RemoteSender<Message>,
    ) -> bool {
        let mut new_ready: Vec<(String, PathBuf)> = Vec::new();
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
                self.entries.insert(url.to_owned(), PosterState::Ready);
                new_ready.push((url.to_owned(), cached));
                continue;
            }
            self.entries.insert(url.to_owned(), PosterState::Loading);
            let url_owned = url.to_owned();
            let remote = remote.clone();
            let inbox = Arc::clone(&self.inbox);
            runtime::runtime().spawn(async move {
                let path = fetch_and_cache(&url_owned).await;
                enqueue_completion(inbox, remote, url_owned, path);
            });
        }
        if !new_ready.is_empty() {
            let map = Arc::make_mut(&mut self.ready_paths);
            for (url, path) in new_ready {
                map.insert(url, path);
            }
            return true;
        }
        false
    }

    pub fn drain_completions(&mut self) -> bool {
        let batch = {
            let mut guard = self
                .inbox
                .batch
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            std::mem::take(&mut *guard)
        };
        if batch.is_empty() {
            return false;
        }
        let mut ready_added: Vec<(String, PathBuf)> = Vec::new();
        for (url, path) in batch {
            match path {
                Some(path) => {
                    self.entries.insert(url.clone(), PosterState::Ready);
                    ready_added.push((url, path));
                }
                None => {
                    self.entries.insert(url, PosterState::Failed);
                }
            }
        }
        if !ready_added.is_empty() {
            let map = Arc::make_mut(&mut self.ready_paths);
            for (url, path) in ready_added {
                map.insert(url, path);
            }
            return true;
        }
        false
    }

    pub fn retry_failed(&mut self) {
        self.entries
            .retain(|_, state| !matches!(state, PosterState::Failed));
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.ready_paths = Arc::new(HashMap::new());
    }
}

fn enqueue_completion(
    inbox: Arc<ReadyInbox>,
    remote: RemoteSender<Message>,
    url: String,
    path: Option<PathBuf>,
) {
    {
        let mut guard = inbox
            .batch
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.push((url, path));
    }
    if inbox
        .scheduled
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        // Coalesce burst arrivals so loading a page of posters triggers a
        // handful of UI updates rather than one full rebuild per image.
        runtime::runtime().spawn(async move {
            tokio::time::sleep(COALESCE_WINDOW).await;
            inbox.scheduled.store(false, Ordering::Release);
            let _ = remote.send(Message::PostersLoaded);
        });
    }
}

fn is_http_url(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

async fn fetch_and_cache(url: &str) -> Option<PathBuf> {
    let _permit = permits().acquire().await.ok()?;
    let bytes = download_with_retry(url).await?;
    if validate_image_header(&bytes).is_none() {
        tracing::warn!("rejected invalid poster image header from {url}");
        return None;
    }
    let key = url.to_owned();
    tokio::task::spawn_blocking(move || ImageCache::put_path(&key, &bytes))
        .await
        .ok()
        .flatten()
}

async fn download_with_retry(url: &str) -> Option<Vec<u8>> {
    for attempt in 0..2 {
        match download_bounded(url).await {
            Ok(bytes) => return Some(bytes),
            Err(DownloadFailure::Retryable(reason)) if attempt == 0 => {
                tracing::debug!("poster download transient failure ({reason}) for {url}; retrying");
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            Err(DownloadFailure::Retryable(reason) | DownloadFailure::Fatal(reason)) => {
                tracing::warn!("poster download failed ({reason}) for {url}");
                return None;
            }
        }
    }
    None
}

enum DownloadFailure {
    Retryable(String),
    Fatal(String),
}

async fn download_bounded(url: &str) -> Result<Vec<u8>, DownloadFailure> {
    let mut response = client()
        .get(url)
        .header("User-Agent", USER_AGENT)
        .send()
        .await
        .map_err(|error| DownloadFailure::Retryable(error.without_url().to_string()))?;
    let status = response.status();
    if !status.is_success() {
        let reason = format!("HTTP {}", status.as_u16());
        if status.is_server_error() || status.as_u16() == 429 || status.as_u16() == 408 {
            return Err(DownloadFailure::Retryable(reason));
        }
        return Err(DownloadFailure::Fatal(reason));
    }
    if response
        .content_length()
        .is_some_and(|len| len as usize > MAX_IMAGE_BYTES)
    {
        return Err(DownloadFailure::Fatal(
            "image exceeds size limit".to_owned(),
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| DownloadFailure::Retryable(error.without_url().to_string()))?
    {
        if bytes.len().saturating_add(chunk.len()) > MAX_IMAGE_BYTES {
            return Err(DownloadFailure::Fatal(
                "image exceeds size limit".to_owned(),
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err(DownloadFailure::Retryable("empty body".to_owned()));
    }
    Ok(bytes)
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
