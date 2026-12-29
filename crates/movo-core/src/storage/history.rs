use super::StorageError;
use crate::client::models::MediaType;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use time::OffsetDateTime;

/// Current UTC timestamp for watch history entries.
pub fn now_utc() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

// ponytail: process-wide lock; add OS file locking if multiple app instances must share progress.
static HISTORY_WRITE: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchHistoryEntry {
    pub media_id: i64,
    pub title: String,
    pub orig_title: Option<String>,
    pub url: String,
    pub poster_url: Option<String>,
    pub media_type: MediaType,
    pub season: Option<i64>,
    pub episode: Option<i64>,
    pub episode_title: Option<String>,
    pub translator_id: Option<i64>,
    pub translator_name: Option<String>,
    pub position_secs: f64,
    pub duration_secs: f64,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// How close to the end a stopped playback counts as finished. A player that
/// closes on the credits should start the title over next time, not resume
/// into the last few seconds and end again at once.
const FINISHED_MARGIN_SECS: f64 = 10.0;

impl WatchHistoryEntry {
    pub fn progress_fraction(&self) -> f64 {
        if self.duration_secs > 0.0 {
            (self.position_secs / self.duration_secs).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn is_finished(&self) -> bool {
        self.duration_secs > 0.0 && self.position_secs >= self.duration_secs - FINISHED_MARGIN_SECS
    }

    /// Where playback should start when this entry is played again.
    pub fn resume_secs(&self) -> f64 {
        if self.is_finished() {
            0.0
        } else {
            self.position_secs.max(0.0)
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WatchHistory {
    pub entries: Vec<WatchHistoryEntry>,
}

impl WatchHistory {
    pub fn file_path(user_id: &str) -> PathBuf {
        super::account_file(user_id, "watch_history.json")
    }

    pub fn load(user_id: &str) -> Result<Self, StorageError> {
        let path = Self::file_path(user_id);
        super::load_json_checked::<WatchHistory>(&path).map(|history| history.unwrap_or_default())
    }

    fn save(&self, user_id: &str) -> Result<(), StorageError> {
        super::save_json(&Self::file_path(user_id), self)
    }

    fn update_entry(
        &mut self,
        user_id: &str,
        entry: WatchHistoryEntry,
    ) -> Result<(), StorageError> {
        // Remove existing entry for same media and season/episode if exists
        self.entries.retain(|e| {
            !(e.media_id == entry.media_id
                && e.season == entry.season
                && e.episode == entry.episode)
        });
        // Insert at beginning (most recently watched first)
        self.entries.insert(0, entry);
        // Keep last 100 entries
        if self.entries.len() > 100 {
            self.entries.truncate(100);
        }
        self.save(user_id)
    }

    pub fn update_entry_for(user_id: &str, entry: WatchHistoryEntry) -> Result<(), StorageError> {
        let _write = HISTORY_WRITE
            .lock()
            .map_err(|_| StorageError::LockPoisoned("Watch history"))?;
        Self::load(user_id)?.update_entry(user_id, entry)
    }

    pub fn remove_media_for(user_id: &str, media_id: i64) -> Result<(), StorageError> {
        let _write = HISTORY_WRITE
            .lock()
            .map_err(|_| StorageError::LockPoisoned("Watch history"))?;
        Self::load(user_id)?.remove_media(user_id, media_id)
    }

    pub fn reconcile_media(
        user_id: &str,
        media_ids: &std::collections::HashSet<i64>,
        protect_since: OffsetDateTime,
    ) -> Result<Self, StorageError> {
        let _write = HISTORY_WRITE
            .lock()
            .map_err(|_| StorageError::LockPoisoned("Watch history"))?;
        let mut history = Self::load(user_id)?;
        history.retain_media_since(user_id, media_ids, protect_since)?;
        Ok(history)
    }

    pub fn get_entry(
        &self,
        media_id: i64,
        season: Option<i64>,
        episode: Option<i64>,
    ) -> Option<&WatchHistoryEntry> {
        self.entries
            .iter()
            .find(|e| e.media_id == media_id && e.season == season && e.episode == episode)
    }

    /// The most recently played entry of a title, whichever episode it was.
    pub fn latest_for(&self, media_id: i64) -> Option<&WatchHistoryEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.media_id == media_id)
            .max_by_key(|entry| entry.updated_at)
    }

    fn remove_media(&mut self, user_id: &str, media_id: i64) -> Result<(), StorageError> {
        let previous_len = self.entries.len();
        self.entries.retain(|entry| entry.media_id != media_id);
        if self.entries.len() == previous_len {
            Ok(())
        } else {
            self.save(user_id)
        }
    }

    fn retain_media_since(
        &mut self,
        user_id: &str,
        media_ids: &std::collections::HashSet<i64>,
        protect_since: OffsetDateTime,
    ) -> Result<(), StorageError> {
        let previous_len = self.entries.len();
        self.entries.retain(|entry| {
            media_ids.contains(&entry.media_id) || entry.updated_at >= protect_since
        });
        if self.entries.len() == previous_len {
            Ok(())
        } else {
            self.save(user_id)
        }
    }
}

#[cfg(test)]
mod tests;
