use super::models::ServerHistoryEntry;
use super::{auth, blocking, RezkaClient, SyncedHistory};
use crate::error::{ClientError, ErrorKind};
use crate::storage::history::WatchHistory;
use std::collections::HashSet;
use std::time::Duration;

fn history_entry_matches(
    entry: &ServerHistoryEntry,
    post_id: i64,
    season: Option<i64>,
    episode: Option<i64>,
) -> bool {
    if entry.media_id() != Some(post_id) {
        return false;
    }
    let (Some(season), Some(episode)) = (season, episode) else {
        return true;
    };
    // The row has to agree wherever it states a season or an episode.
    let (row_season, row_episode) = entry.labelled_position();
    row_season.is_none_or(|at| at == season) && row_episode.is_none_or(|at| at == episode)
}

impl RezkaClient {
    pub async fn sync_history(&self) -> Result<SyncedHistory, ClientError> {
        let user_id = self
            .user()
            .map(|user| user.user_id.clone())
            .ok_or_else(|| "Authentication required".to_string())?;
        let entries = self.fetch_history().await?;
        let media_ids = entries
            .iter()
            .filter_map(ServerHistoryEntry::media_id)
            .collect::<HashSet<_>>();
        let protect_since = crate::storage::history::now_utc() - time::Duration::minutes(5);
        let local = blocking("Syncing history", move || {
            WatchHistory::reconcile_media(&user_id, &media_ids, protect_since)
        })
        .await??;
        Ok(SyncedHistory { entries, local })
    }

    pub async fn save_watch(
        &self,
        post_id: i64,
        translator_id: i64,
        season: Option<i64>,
        episode: Option<i64>,
    ) -> Result<(), ClientError> {
        self.ensure_signed_in()?;
        if post_id <= 0 || translator_id <= 0 {
            return Err(ClientError::from(
                "Cannot sync history without valid media and voice-over IDs".to_string(),
            ));
        }
        auth::save_watch(&self.session, post_id, translator_id, season, episode).await?;
        self.wait_for_history_entry(post_id, season, episode)
            .await
            .map(|_| ())
    }

    pub async fn remove_history(&self, id: &str) -> Result<(), ClientError> {
        self.remove_history_with_media(id).await.map(|_| ())
    }

    pub async fn remove_history_with_media(&self, id: &str) -> Result<i64, ClientError> {
        let user_id = self
            .user()
            .ok_or_else(|| "Authentication required".to_string())?
            .user_id;
        let media_id = self.remove_history_remote(id, None).await?;
        blocking("Removing the history item", move || {
            WatchHistory::remove_media_for(&user_id, media_id)
        })
        .await??;
        Ok(media_id)
    }

    /// Removes a history entry on the server without touching desktop local
    /// `watch_history.json`. Skips the pre-fetch lookup when the caller
    /// already passes `known_media_id`.
    pub async fn remove_history_remote(
        &self,
        id: &str,
        known_media_id: Option<i64>,
    ) -> Result<i64, ClientError> {
        self.ensure_signed_in()?;
        let media_id = match known_media_id.filter(|&id| id > 0) {
            Some(media_id) => media_id,
            None => auth::fetch_history(&self.session)
                .await?
                .into_iter()
                .find(|entry| entry.id == id)
                .and_then(|entry| entry.media_id())
                .ok_or_else(|| "History item was not found".to_string())?,
        };
        auth::remove_history(&self.session, id).await?;
        let _ = self.wait_for_history_absence(id).await;
        Ok(media_id)
    }

    pub async fn set_history_watched(&self, id: &str, watched: bool) -> Result<(), ClientError> {
        self.ensure_signed_in()?;
        let current = auth::fetch_history(&self.session).await?;
        let entry = current
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| "History item was not found".to_string())?;
        if entry.is_watched == watched {
            return Ok(());
        }
        let toggle_error = auth::toggle_history_watched(&self.session, id).await.err();
        // The endpoint flips the flag rather than setting it, so the request is
        // never retried. Read the state back instead: a toggle whose reply was
        // lost still landed, and reporting failure for it would be wrong.
        let confirmed = auth::fetch_history(&self.session)
            .await?
            .into_iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| "History item was not found".to_string())?;
        if confirmed.is_watched == watched {
            Ok(())
        } else if let Some(error) = toggle_error {
            Err(error)
        } else {
            Err(ClientError::new(
                ErrorKind::Other,
                "The account did not confirm the watched state",
            ))
        }
    }

    async fn wait_for_history_entry(
        &self,
        post_id: i64,
        season: Option<i64>,
        episode: Option<i64>,
    ) -> Result<ServerHistoryEntry, ClientError> {
        for attempt in 0..10 {
            let entries = auth::fetch_history(&self.session).await?;
            log::debug!(
                "history readback {attempt}: {} rows, looking for {post_id} S{season:?}E{episode:?}; first rows: {:?}",
                entries.len(),
                entries
                    .iter()
                    .take(3)
                    .map(|entry| (entry.url.as_str(), entry.info.as_deref()))
                    .collect::<Vec<_>>()
            );
            if let Some(entry) = entries
                .into_iter()
                .find(|entry| history_entry_matches(entry, post_id, season, episode))
            {
                return Ok(entry);
            }
            if attempt < 9 {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
        Err(ClientError::new(
            ErrorKind::Other,
            "Saved history item was not found",
        ))
    }

    async fn wait_for_history_absence(&self, id: &str) -> Result<(), ClientError> {
        for attempt in 0..10 {
            if !auth::fetch_history(&self.session)
                .await?
                .iter()
                .any(|entry| entry.id == id)
            {
                return Ok(());
            }
            if attempt < 9 {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
        Err(ClientError::new(
            ErrorKind::Other,
            "The account did not confirm history removal",
        ))
    }
}

#[cfg(test)]
mod tests;
