use crate::api;
use crate::i18n::tr;
use movo_core::error::ClientError;
use movo_core::storage::StorageError;

#[derive(Debug, Clone, thiserror::Error)]
pub enum AuthError {
    #[error("{0}")]
    Client(#[from] ClientError),
    #[error("{}", tr!("err-restore-stopped"))]
    RestoreStopped,
    #[error("{}", tr!("account-sign-in-stopped"))]
    SignInStopped,
    #[error("{}", tr!("account-sign-out-stopped"))]
    SignOutStopped,
}

impl AuthError {
    pub fn describe(&self) -> String {
        match self {
            Self::Client(error) => api::describe(error),
            _ => self.to_string(),
        }
    }
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum PlaybackError {
    #[error("{}", tr!("play-history-stopped"))]
    HistoryStopped,
    #[error("{0}")]
    History(String),
    #[error("{}", tr!("play-save-stopped"))]
    SaveStopped,
    #[error("{}", tr!("play-mpv-stopped"))]
    MpvStopped,
    #[error("{}", tr!("play-vlc-stopped"))]
    VlcStopped,
    #[error("{}", tr!("play-custom-stopped"))]
    CustomStopped,
    #[error(
        "{}",
        tr!(
            "play-start-failed",
            command = command.as_str(),
            error = reason.as_str()
        )
    )]
    SpawnFailed { command: String, reason: String },
}

impl From<StorageError> for PlaybackError {
    fn from(error: StorageError) -> Self {
        Self::History(error.to_string())
    }
}
