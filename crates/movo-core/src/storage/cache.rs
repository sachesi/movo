use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::SystemTime;

/// Some ten thousand posters at the size a grid shows them.
const MAX_CACHE_BYTES: u64 = 512 * 1024 * 1024;
/// Limit directory scans to once every 64 writes during normal browsing.
const AUTO_TRIM_WRITE_INTERVAL: u64 = 64;
/// Also trim once 16 MiB have been written so large payloads stay bounded.
const AUTO_TRIM_BYTE_THRESHOLD: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy)]
struct TrimPolicy {
    max_bytes: u64,
    write_interval: u64,
    byte_threshold: u64,
}

const DEFAULT_TRIM_POLICY: TrimPolicy = TrimPolicy {
    max_bytes: MAX_CACHE_BYTES,
    write_interval: AUTO_TRIM_WRITE_INTERVAL,
    byte_threshold: AUTO_TRIM_BYTE_THRESHOLD,
};

struct TrimTracker {
    writes_since_trim: AtomicU64,
    bytes_since_trim: AtomicU64,
    trimming: AtomicBool,
}

impl TrimTracker {
    const fn new() -> Self {
        Self {
            writes_since_trim: AtomicU64::new(0),
            bytes_since_trim: AtomicU64::new(0),
            trimming: AtomicBool::new(false),
        }
    }

    fn record_write(&self, bytes: u64, write_interval: u64, byte_threshold: u64) -> bool {
        let writes = self
            .writes_since_trim
            .fetch_add(1, Ordering::Relaxed)
            .saturating_add(1);
        let written = self
            .bytes_since_trim
            .fetch_add(bytes, Ordering::Relaxed)
            .saturating_add(bytes);
        if (write_interval > 0 && writes >= write_interval)
            || (byte_threshold > 0 && written >= byte_threshold)
        {
            self.reset_counters();
            true
        } else {
            false
        }
    }

    fn reset_counters(&self) {
        self.writes_since_trim.store(0, Ordering::Relaxed);
        self.bytes_since_trim.store(0, Ordering::Relaxed);
    }

    fn try_lock(&self) -> Option<TrimGuard<'_>> {
        self.trimming
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| TrimGuard { tracker: self })
    }
}

struct TrimGuard<'a> {
    tracker: &'a TrimTracker,
}

impl Drop for TrimGuard<'_> {
    fn drop(&mut self) {
        self.tracker.trimming.store(false, Ordering::Release);
    }
}

static TRIM_TRACKER: TrimTracker = TrimTracker::new();

pub struct ImageCache;

impl ImageCache {
    fn cache_dir() -> PathBuf {
        let dir = match super::project_dirs() {
            Some(dirs) => dirs.cache_dir().join("posters"),
            None => PathBuf::from(".cache/posters"),
        };
        // Which posters are here says what the user browsed and watched.
        let _ = super::create_private_dir(&dir);
        dir
    }

    /// The cache directory, resolved and created once.
    ///
    /// [`cache_dir`](Self::cache_dir) creates the directory on every call, and
    /// every poster shown asks for its path at least once.
    fn resolved_dir() -> &'static PathBuf {
        static DIR: OnceLock<PathBuf> = OnceLock::new();
        DIR.get_or_init(Self::cache_dir)
    }

    fn key_name(url: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(url.as_bytes());
        format!("{}.img", hex::encode(hasher.finalize()))
    }

    fn key_path(url: &str) -> PathBuf {
        Self::resolved_dir().join(Self::key_name(url))
    }

    pub fn get(url: &str) -> Option<Vec<u8>> {
        read_cached(&Self::key_path(url))
    }

    /// Path to an already-cached poster file on disk, if present.
    pub fn cached_path(url: &str) -> Option<PathBuf> {
        let path = Self::key_path(url);
        path.is_file().then_some(path)
    }

    /// Writes beside the final name and renames, so a reader never sees half
    /// a poster.
    pub fn put(url: &str, bytes: &[u8]) {
        let _ = Self::put_path(url, bytes);
    }

    /// Writes `bytes` atomically with owner-only permissions and returns the
    /// cached file path on success.
    pub fn put_path(url: &str, bytes: &[u8]) -> Option<PathBuf> {
        put_in_dir(
            Self::resolved_dir(),
            &Self::key_name(url),
            bytes,
            DEFAULT_TRIM_POLICY,
            &TRIM_TRACKER,
        )
    }

    /// Removes the oldest posters until the cache fits its limit.
    pub fn trim() {
        TRIM_TRACKER.reset_counters();
        if let Some(_guard) = TRIM_TRACKER.try_lock() {
            trim_dir(Self::resolved_dir(), MAX_CACHE_BYTES);
        }
    }

    pub fn clear() {
        let dir = Self::cache_dir();
        let _ = fs::remove_dir_all(&dir);
        let _ = super::create_private_dir(&dir);
        TRIM_TRACKER.reset_counters();
    }
}

fn read_cached(path: &Path) -> Option<Vec<u8>> {
    fs::read(path).ok()
}

fn put_in_dir(
    dir: &Path,
    file_name: &str,
    bytes: &[u8],
    policy: TrimPolicy,
    tracker: &TrimTracker,
) -> Option<PathBuf> {
    if super::create_private_dir(dir).is_err() {
        return None;
    }
    let path = dir.join(file_name);
    let temporary = path.with_extension(format!(
        "tmp-{}-{}",
        std::process::id(),
        super::SAVE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let write_result = super::create_private_file(&temporary)
        .and_then(|mut file| file.write_all(bytes))
        .and_then(|()| fs::rename(&temporary, &path));
    if write_result.is_err() {
        let _ = fs::remove_file(&temporary);
        return None;
    }
    let written = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if tracker.record_write(written, policy.write_interval, policy.byte_threshold) {
        if let Some(_guard) = tracker.try_lock() {
            trim_dir(dir, policy.max_bytes);
        }
    }
    Some(path)
}

fn is_temp_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.starts_with("tmp-"))
}

fn trim_dir(dir: &Path, max_bytes: u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if is_temp_file(&path) {
                return None;
            }
            let metadata = entry.metadata().ok()?;
            metadata
                .is_file()
                .then(|| Some((metadata.modified().ok()?, metadata.len(), path)))?
        })
        .collect();
    let mut total: u64 = files
        .iter()
        .fold(0u64, |acc, (_, size, _)| acc.saturating_add(*size));
    if total <= max_bytes {
        return;
    }
    files.sort_unstable();
    for (_, size, path) in files {
        if total <= max_bytes {
            break;
        }
        if fs::remove_file(path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
}

#[cfg(test)]
mod tests;
