use super::cookies::{is_anubis_cookie_header, StoredCookie};
use super::{RezkaSession, OFFICIAL_MIRROR};
use crate::error::{ClientError, ErrorKind};
use serde::{Deserialize, Serialize};

#[cfg(not(target_os = "android"))]
const KEYRING_SERVICE: &str = "io.github.sachesi.Movo";
const SESSION_VERSION: u8 = 1;

#[derive(Serialize, Deserialize)]
pub(crate) struct SessionSecret {
    version: u8,
    provider: String,
    user_id: String,
    cookies: Vec<StoredCookie>,
}

impl RezkaSession {
    pub fn export_session(&self) -> Result<String, ClientError> {
        let user_id = self
            .authenticated_user_id()
            .ok_or_else(|| "Authentication required".to_string())?;
        serde_json::to_string(&SessionSecret {
            version: SESSION_VERSION,
            provider: OFFICIAL_MIRROR.to_string(),
            user_id,
            cookies: self.cookie_jar.persistent_snapshot(),
        })
        .map_err(|error| {
            ClientError::new(
                ErrorKind::Other,
                format!("Could not serialize session: {error}"),
            )
        })
    }

    pub fn import_session(&self, secret: &str) -> Result<String, ClientError> {
        let secret: SessionSecret = serde_json::from_str(secret)
            .map_err(|_| ClientError::new(ErrorKind::Session, "Stored session is invalid"))?;
        if secret.version != SESSION_VERSION
            || secret.provider != OFFICIAL_MIRROR
            || secret.user_id.is_empty()
            || secret.cookies.is_empty()
        {
            return Err(ClientError::new(
                ErrorKind::Session,
                "Stored session is invalid",
            ));
        }
        let cookies: Vec<StoredCookie> = secret
            .cookies
            .into_iter()
            .filter(|cookie| !is_anubis_cookie_header(&cookie.header))
            .collect();
        self.cookie_jar.replace(&cookies);
        if self.authenticated_user_id().as_deref() == Some(secret.user_id.as_str()) {
            Ok(secret.user_id)
        } else {
            self.cookie_jar.clear();
            Err(ClientError::new(
                ErrorKind::Session,
                "Stored session is invalid",
            ))
        }
    }

    #[cfg(not(target_os = "android"))]
    pub fn persist_session(&self, user_id: &str) -> Result<(), ClientError> {
        if self.base_url != OFFICIAL_MIRROR {
            return Err(ClientError::new(
                ErrorKind::Session,
                "Only official-provider sessions can be persisted",
            ));
        }
        if self.authenticated_user_id().as_deref() != Some(user_id) {
            return Err(ClientError::new(
                ErrorKind::Session,
                "Cannot persist an unverified session",
            ));
        }
        let secret = SessionSecret {
            version: SESSION_VERSION,
            provider: OFFICIAL_MIRROR.to_string(),
            user_id: user_id.to_string(),
            cookies: self.cookie_jar.persistent_snapshot(),
        };
        let secret = serde_json::to_vec(&secret)
            .map_err(|_| "Failed to serialize the verified session".to_string())?;
        let entry = Self::keyring_entry(user_id)?;
        entry.set_secret(&secret).map_err(|err| {
            log::warn!("failed to persist session in keyring: {err}");
            "System keyring is unavailable; session remains in memory".to_string()
        })?;
        Ok(())
    }

    #[cfg(target_os = "android")]
    pub fn persist_session(&self, _user_id: &str) -> Result<(), ClientError> {
        Err("Android stores sessions in the platform keystore"
            .to_string()
            .into())
    }

    #[cfg(not(target_os = "android"))]
    pub fn restore_session(&self, user_id: &str) -> Result<bool, ClientError> {
        let entry = Self::keyring_entry(user_id)?;
        let secret = match entry.get_secret() {
            Ok(secret) => secret,
            Err(keyring::Error::NoEntry) => {
                self.cookie_jar.clear();
                return Ok(false);
            }
            Err(err) => {
                log::warn!("failed to restore session from keyring: {err}");
                return Err("System keyring is unavailable; session was not restored"
                    .to_string()
                    .into());
            }
        };
        let secret: SessionSecret = match serde_json::from_slice(&secret) {
            Ok(secret) => secret,
            Err(_) => {
                let _ = entry.delete_credential();
                return Err(ClientError::new(
                    ErrorKind::Session,
                    "Stored session is invalid",
                ));
            }
        };
        if secret.version != SESSION_VERSION
            || secret.provider != OFFICIAL_MIRROR
            || secret.user_id != user_id
        {
            let _ = entry.delete_credential();
            return Err(ClientError::new(
                ErrorKind::Session,
                "Stored session does not match the requested account",
            ));
        }
        let cookies: Vec<StoredCookie> = secret
            .cookies
            .into_iter()
            .filter(|cookie| !is_anubis_cookie_header(&cookie.header))
            .collect();
        self.cookie_jar.replace(&cookies);
        if self.authenticated_user_id().as_deref() == Some(user_id) {
            Ok(true)
        } else {
            self.cookie_jar.clear();
            let _ = entry.delete_credential();
            Ok(false)
        }
    }

    #[cfg(target_os = "android")]
    pub fn restore_session(&self, _user_id: &str) -> Result<bool, ClientError> {
        Ok(false)
    }

    #[cfg(not(target_os = "android"))]
    pub fn clear_session(&self, user_id: Option<&str>) -> Result<(), ClientError> {
        self.invalidate_auth();
        let Some(user_id) = user_id else {
            return Ok(());
        };
        let removed = Self::keyring_entry(user_id).is_ok_and(|entry| {
            matches!(
                entry.delete_credential(),
                Ok(()) | Err(keyring::Error::NoEntry)
            )
        });
        if removed {
            Ok(())
        } else {
            Err(
                "System keyring is unavailable; stored session was not removed"
                    .to_string()
                    .into(),
            )
        }
    }

    #[cfg(target_os = "android")]
    pub fn clear_session(&self, _user_id: Option<&str>) -> Result<(), ClientError> {
        self.invalidate_auth();
        Ok(())
    }

    #[cfg(not(target_os = "android"))]
    fn keyring_entry(user_id: &str) -> Result<keyring::Entry, ClientError> {
        keyring::Entry::new(KEYRING_SERVICE, &format!("hdrzk.org:{user_id}")).map_err(|err| {
            log::warn!("failed to open keyring entry: {err}");
            "System keyring is unavailable".to_string().into()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::cookies::SharedCookieJar;
    use super::*;
    use url::Url;

    #[test]
    fn session_secret_preserves_cookie_metadata() {
        let url = Url::parse(OFFICIAL_MIRROR).unwrap();
        let jar = SharedCookieJar::default();
        jar.add_cookie_str(
            "dle_user_id=42; Domain=hdrzk.org; Path=/user; Expires=Wed, 21 Oct 2037 07:28:00 GMT; Secure; HttpOnly",
            &url,
        );

        let cookies = jar.snapshot();
        assert_eq!(cookies.len(), 1);
        assert!(cookies[0]
            .header
            .contains("Expires=Wed, 21 Oct 2037 07:28:00 GMT"));
        assert!(cookies[0].header.contains("Path=/user"));
        assert!(cookies[0].header.contains("Domain=hdrzk.org"));
        assert!(cookies[0].header.contains("Secure"));
        assert!(cookies[0].header.contains("HttpOnly"));

        let serialized = serde_json::to_vec(&SessionSecret {
            version: SESSION_VERSION,
            provider: OFFICIAL_MIRROR.to_string(),
            user_id: "42".to_string(),
            cookies,
        })
        .unwrap();
        let restored: SessionSecret = serde_json::from_slice(&serialized).unwrap();
        assert_eq!(restored.cookies.len(), 1);
        assert!(restored.cookies[0].header.contains("HttpOnly"));
    }

    #[test]
    fn exported_session_restores_authenticated_cookies() {
        let original = RezkaSession::new_for_test("https://example.com");
        original.authenticate_for_test("42");
        let secret = original.export_session().unwrap();
        let restored = RezkaSession::new_for_test("https://example.com");

        assert_eq!(restored.import_session(&secret).unwrap(), "42");
        assert_eq!(restored.authenticated_user_id().as_deref(), Some("42"));
    }

    #[test]
    fn exported_session_excludes_anubis_cookies() {
        let original = RezkaSession::new_for_test("https://example.com");
        original.authenticate_for_test("42");
        let url = Url::parse("https://example.com").unwrap();
        original
            .cookie_jar
            .add_cookie_str("techaro.lol-anubis-auth=stale-token; Path=/", &url);

        let secret = original.export_session().unwrap();
        assert!(
            !secret.contains("anubis"),
            "unexpected anubis cookie in {secret}"
        );
    }

    #[test]
    fn imported_session_drops_legacy_anubis_cookies() {
        let legacy = serde_json::to_string(&SessionSecret {
            version: SESSION_VERSION,
            provider: OFFICIAL_MIRROR.to_string(),
            user_id: "42".to_string(),
            cookies: vec![
                StoredCookie {
                    url: "https://example.com/".to_string(),
                    header: "dle_user_id=42; Path=/".to_string(),
                },
                StoredCookie {
                    url: "https://example.com/".to_string(),
                    header: "dle_password=hash; Path=/".to_string(),
                },
                StoredCookie {
                    url: "https://example.com/".to_string(),
                    header: "techaro.lol-anubis-auth=stale; Path=/".to_string(),
                },
            ],
        })
        .unwrap();

        let restored = RezkaSession::new_for_test("https://example.com");
        assert_eq!(restored.import_session(&legacy).unwrap(), "42");
        assert!(restored
            .cookie_jar
            .snapshot()
            .iter()
            .all(|cookie| !cookie.header.contains("anubis")));
    }

    #[cfg(not(target_os = "android"))]
    #[test]
    #[ignore = "needs a live Secret Service daemon"]
    fn keyring_persist_and_restore_round_trip() {
        let original = RezkaSession::new();
        original.authenticate_for_test("999999");
        original.persist_session("999999").unwrap();

        let restored = RezkaSession::new();
        assert!(restored.restore_session("999999").unwrap());
        assert_eq!(restored.authenticated_user_id().as_deref(), Some("999999"));

        restored.clear_session(Some("999999")).unwrap();
        let after_clear = RezkaSession::new();
        assert!(!after_clear.restore_session("999999").unwrap());
    }
}
