pub mod cache;
pub mod history;
pub mod search_history;
pub mod seen_notifications;
pub mod settings;

use crate::error::{ClientError, ErrorKind};
use directories::ProjectDirs;
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::io::{ErrorKind as IoErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("Failed to read {path:?}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to parse {path:?}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("Failed to serialize data: {0}")]
    Serialize(#[source] serde_json::Error),
    #[error("Failed to write to {path:?}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{0} is unavailable")]
    LockPoisoned(&'static str),
}

impl From<StorageError> for ClientError {
    fn from(error: StorageError) -> Self {
        let kind = match &error {
            StorageError::Parse { .. } => ErrorKind::Malformed,
            _ => ErrorKind::Other,
        };
        Self::new(kind, error.to_string())
    }
}

/// The application's directories, or `None` where the platform has no home to
/// resolve them against. Callers fall back to a relative path.
pub fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("org", "gnome", "Movo")
}

/// Path to one of an account's data files, with the directory created.
///
/// Accounts are keyed by the hex encoding of the user id rather than the id
/// itself, so that a provider id never becomes a directory name.
pub fn account_file(user_id: &str, name: &str) -> PathBuf {
    let account = format!("user-{}", hex::encode(user_id));
    match project_dirs() {
        Some(dirs) => {
            let data_dir = dirs.data_dir().join("accounts").join(account);
            let _ = create_private_dir(&data_dir);
            data_dir.join(name)
        }
        None => PathBuf::from("accounts").join(account).join(name),
    }
}

/// Creates `path` and its parents, readable only by the account that owns it.
///
/// What lands here is what the user watched and searched for, which is nobody
/// else's business on a shared machine.
fn create_private_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)?;
        // The builder leaves a directory from an earlier version as it was.
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
    }
    #[cfg(not(unix))]
    fs::create_dir_all(path)
}

/// Opens `path` exclusively for writing, readable only by the account that owns it.
fn create_private_file(path: &Path) -> std::io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

static SAVE_ID: AtomicU64 = AtomicU64::new(0);

/// Bounds JSON state file reads (watch history, settings, search history, and
/// seen notifications) so a corrupt or unexpected file cannot exhaust memory.
const MAX_JSON_FILE_BYTES: u64 = 16 * 1024 * 1024;

pub fn load_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    load_json_checked(path).ok().flatten()
}

pub fn load_json_checked<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, StorageError> {
    load_json_checked_with_limit(path, MAX_JSON_FILE_BYTES)
}

fn load_json_checked_with_limit<T: DeserializeOwned>(
    path: &Path,
    limit: u64,
) -> Result<Option<T>, StorageError> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(source) if source.kind() == IoErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(StorageError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|source| StorageError::Read {
            path: path.to_path_buf(),
            source,
        })?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(StorageError::Read {
            path: path.to_path_buf(),
            source: std::io::Error::new(
                IoErrorKind::InvalidData,
                format!("JSON file exceeds {limit} bytes"),
            ),
        });
    }
    let content = String::from_utf8(bytes).map_err(|err| StorageError::Read {
        path: path.to_path_buf(),
        source: std::io::Error::new(IoErrorKind::InvalidData, err),
    })?;
    serde_json::from_str(&content)
        .map(Some)
        .map_err(|source| StorageError::Parse {
            path: path.to_path_buf(),
            source,
        })
}

pub fn save_json<T: Serialize>(path: &Path, data: &T) -> Result<(), StorageError> {
    if let Some(parent) = path.parent() {
        let _ = create_private_dir(parent);
    }
    let content = serde_json::to_string_pretty(data).map_err(StorageError::Serialize)?;
    let temporary = path.with_extension(format!(
        "tmp-{}-{}",
        std::process::id(),
        SAVE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    create_private_file(&temporary)
        .and_then(|mut file| {
            file.write_all(content.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|source| {
            // The rename never happened, so the partial file is nobody's.
            let _ = fs::remove_file(&temporary);
            StorageError::Write {
                path: path.to_path_buf(),
                source,
            }
        })
}

#[cfg(all(test, unix))]
mod tests;
