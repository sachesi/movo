use super::StorageError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

static SEARCH_HISTORY_WRITE: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchHistory {
    pub values: Vec<String>,
}

impl SearchHistory {
    pub fn file_path(user_id: &str) -> PathBuf {
        super::account_file(user_id, "search_history.json")
    }

    pub fn load(user_id: &str) -> Result<Self, StorageError> {
        let path = Self::file_path(user_id);
        super::load_json_checked::<SearchHistory>(&path).map(|history| history.unwrap_or_default())
    }

    pub fn add_for(user_id: &str, query: &str) -> Result<Vec<String>, StorageError> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(Self::load(user_id)?.values);
        }
        let _write = SEARCH_HISTORY_WRITE
            .lock()
            .map_err(|_| StorageError::LockPoisoned("Search history"))?;
        let mut history = Self::load(user_id)?;
        history.values = with_query(history.values, query);
        super::save_json(&Self::file_path(user_id), &history)?;
        Ok(history.values)
    }

    pub fn clear_for(user_id: &str) -> Result<(), StorageError> {
        let _write = SEARCH_HISTORY_WRITE
            .lock()
            .map_err(|_| StorageError::LockPoisoned("Search history"))?;
        super::save_json(&Self::file_path(user_id), &Self::default())
    }
}

fn with_query(mut values: Vec<String>, query: &str) -> Vec<String> {
    values.retain(|value| !value.eq_ignore_ascii_case(query));
    values.insert(0, query.to_string());
    values.truncate(20);
    values
}

#[cfg(test)]
mod tests;
