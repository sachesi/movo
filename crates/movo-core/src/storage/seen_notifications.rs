use super::StorageError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Mutex;

static SEEN_WRITE: Mutex<()> = Mutex::new(());

/// Notification targets the account holder has already opened.
///
/// The provider has no read state of its own, so unread counts are kept
/// per account on this device.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SeenNotifications {
    pub urls: BTreeSet<String>,
}

impl SeenNotifications {
    pub fn file_path(user_id: &str) -> PathBuf {
        super::account_file(user_id, "seen_notifications.json")
    }

    pub fn load(user_id: &str) -> Self {
        super::load_json(&Self::file_path(user_id)).unwrap_or_default()
    }

    pub fn contains(&self, url: &str) -> bool {
        self.urls.contains(url)
    }

    /// Mark one notification target as seen, keeping only targets that are
    /// still listed so the file cannot grow without bound.
    pub fn mark_seen_for(
        user_id: &str,
        url: &str,
        listed: &[String],
    ) -> Result<Self, StorageError> {
        let _write = SEEN_WRITE
            .lock()
            .map_err(|_| StorageError::LockPoisoned("Notification state"))?;
        let mut seen = Self::load(user_id);
        seen.urls.insert(url.to_string());
        seen.urls.retain(|url| listed.contains(url));
        super::save_json(&Self::file_path(user_id), &seen)?;
        Ok(seen)
    }
}

#[cfg(test)]
mod tests;
