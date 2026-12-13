use super::models::UserProfile;
use super::{auth, blocking, RestoreError, RezkaClient};
use crate::error::{ClientError, ErrorKind};
use std::sync::PoisonError;

impl RezkaClient {
    pub fn export_session(&self) -> Result<String, ClientError> {
        self.ensure_signed_in()?;
        self.session.export_session()
    }

    pub async fn import_session(&self, secret: &str) -> Result<UserProfile, RestoreError> {
        self.session
            .import_session(secret)
            .map_err(RestoreError::rejected)?;
        match auth::check_profile(&self.session).await {
            Ok(Some(profile)) => {
                self.set_account(Some(profile.clone()));
                Ok(profile)
            }
            Ok(None) => {
                self.session.invalidate_auth();
                self.set_account(None);
                Err(RestoreError::rejected(ClientError::new(
                    ErrorKind::Session,
                    "Stored session has expired",
                )))
            }
            Err(error) => {
                // Keep stored credentials on disk/keystore intact, but clear
                // unverified cookies from memory until a later restore succeeds.
                self.session.invalidate_auth();
                self.set_account(None);
                Err(RestoreError::retryable(error))
            }
        }
    }

    /// Signs in without touching the desktop keyring or `settings.json`.
    /// Used by front ends (Android) that manage session persistence themselves.
    pub async fn login_session(
        &self,
        email_or_login: &str,
        password: &str,
    ) -> Result<UserProfile, ClientError> {
        let profile = auth::login_ephemeral(&self.session, email_or_login, password).await?;
        self.set_account(Some(profile.clone()));
        Ok(profile)
    }

    /// Clears the in-memory session without touching desktop settings or keyring.
    pub fn logout_session(&self) {
        self.session.invalidate_auth();
        self.set_account(None);
    }

    pub async fn login(
        &self,
        email_or_login: &str,
        password: &str,
    ) -> Result<UserProfile, ClientError> {
        let mut profile = auth::login(&self.session, email_or_login, password).await?;
        if profile.is_session_persistent {
            let mut settings = blocking(
                "Loading settings",
                crate::storage::settings::AppSettings::load,
            )
            .await?;
            settings.user_id = Some(profile.user_id.clone());
            let saved = settings.clone();
            let save_ok = blocking("Saving settings", move || saved.save())
                .await
                .is_ok_and(|result| result.is_ok());
            if !save_ok {
                profile.is_session_persistent = false;
            }
        }
        self.set_account(Some(profile.clone()));
        Ok(profile)
    }

    pub async fn restore_session(&self) -> Result<Option<UserProfile>, ClientError> {
        let mut settings = blocking(
            "Loading settings",
            crate::storage::settings::AppSettings::load,
        )
        .await?;
        let Some(user_id) = settings.user_id.clone() else {
            return Ok(None);
        };
        let session = self.session.clone();
        let restored = blocking("Restoring the session", move || {
            session.restore_session(&user_id)
        })
        .await??;
        if restored {
            return self.verify_restored_session(&mut settings).await;
        }
        log::warn!("stored keyring session missing or incomplete; clearing saved user_id");
        settings.user_id = None;
        let saved = settings.clone();
        blocking("Saving settings", move || saved.save()).await??;
        self.set_account(None);
        Ok(None)
    }

    async fn verify_restored_session(
        &self,
        settings: &mut crate::storage::settings::AppSettings,
    ) -> Result<Option<UserProfile>, ClientError> {
        match auth::check_profile(&self.session).await {
            Ok(Some(profile)) => {
                self.set_account(Some(profile.clone()));
                Ok(Some(profile))
            }
            Ok(None) => {
                log::warn!("restored session rejected by profile check; clearing saved session");
                self.set_account(None);
                let user_id = settings.user_id.take();
                let session = self.session.clone();
                let _ = blocking("Clearing the session", move || {
                    session.clear_session(user_id.as_deref())
                })
                .await;
                let saved = settings.clone();
                blocking("Saving settings", move || saved.save()).await??;
                Ok(None)
            }
            Err(error) => {
                // Keep stored credentials intact when verification never reached
                // the provider, while clearing unverified cookies from memory.
                self.session.invalidate_auth();
                self.set_account(None);
                Err(error)
            }
        }
    }

    pub async fn logout(&self) -> Result<(), ClientError> {
        let user_id = self
            .account
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .user
            .as_ref()
            .map(|user| user.user_id.clone());
        let session = self.session.clone();
        let logout_id = user_id.clone();
        let result = blocking("Signing out", move || {
            auth::logout(&session, logout_id.as_deref())
        })
        .await
        .and_then(|inner| inner.map_err(ClientError::from));
        self.set_account(None);
        let mut settings = blocking(
            "Loading settings",
            crate::storage::settings::AppSettings::load,
        )
        .await?;
        settings.user_id = None;
        let saved = settings.clone();
        let settings_cleared = blocking("Saving settings", move || saved.save())
            .await
            .is_ok_and(|inner| inner.is_ok());
        match (result, settings_cleared) {
            (Ok(()), true) => Ok(()),
            (Err(error), true) => Err(error),
            (Ok(()), false) => Err(ClientError::from(
                "Account selection could not be cleared".to_string(),
            )),
            (Err(_), false) => Err(ClientError::from(
                "Stored session and account selection could not be fully cleared".to_string(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::test_support::{authenticated_test_client, read_request};
    use std::net::TcpListener;

    #[tokio::test]
    async fn transient_import_verification_error_clears_memory_cookies_without_rejecting() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for _ in 0..3 {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = read_request(&mut stream);
                let body = "upstream error";
                let reply = format!(
                    "HTTP/1.1 503 Service Unavailable\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = std::io::Write::write_all(&mut stream, reply.as_bytes());
            }
        });

        let donor = authenticated_test_client(&base_url);
        let secret = donor.export_session().expect("exported session");
        let target = RezkaClient {
            session: crate::client::session::RezkaSession::new_for_test(&base_url),
            account: Default::default(),
            hidden_countries: Default::default(),
        };

        let Err(restore_err) = target.import_session(&secret).await else {
            panic!("expected transient 503 restore error");
        };
        assert!(!restore_err.is_rejected);
        assert!(target.user().is_none());
        assert!(
            target.session().authenticated_user_id().is_none(),
            "unverified cookies should be cleared from memory after transient failure"
        );
        server.join().unwrap();
    }
}
