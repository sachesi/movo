use reqwest::cookie::{CookieStore, Jar};
use reqwest::header::HeaderValue;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, PoisonError, RwLock};
use url::Url;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct StoredCookie {
    pub(super) url: String,
    pub(super) header: String,
}

#[derive(Clone)]
struct RememberedCookie {
    identity: (String, String, String),
    stored: StoredCookie,
}

#[derive(Default)]
pub(super) struct SharedCookieJar {
    state: RwLock<CookieState>,
}

#[derive(Default)]
struct CookieState {
    jar: Arc<Jar>,
    stored: Vec<RememberedCookie>,
    auth_epoch: u64,
}

impl SharedCookieJar {
    pub(super) fn add_cookie_str(&self, header: &str, url: &Url) {
        let mut state = self.state.write().unwrap_or_else(PoisonError::into_inner);
        state.jar.add_cookie_str(header, url);
        Self::remember(&mut state.stored, header, url);
    }

    fn remember(stored: &mut Vec<RememberedCookie>, header: &str, url: &Url) {
        let Some(identity) = cookie_identity(header, url) else {
            return;
        };
        stored.retain(|cookie| cookie.identity != identity);
        if is_deleting_cookie(header) {
            return;
        }
        stored.push(RememberedCookie {
            identity,
            stored: StoredCookie {
                url: url.as_str().to_string(),
                header: header.to_string(),
            },
        });
    }

    pub(super) fn replace(&self, cookies: &[StoredCookie]) {
        let jar = Arc::new(Jar::default());
        let mut restored = Vec::with_capacity(cookies.len());
        for cookie in cookies {
            if let Ok(url) = Url::parse(&cookie.url) {
                jar.add_cookie_str(&cookie.header, &url);
                Self::remember(&mut restored, &cookie.header, &url);
            }
        }
        let mut state = self.state.write().unwrap_or_else(PoisonError::into_inner);
        state.jar = jar;
        state.stored = restored;
        state.auth_epoch = state.auth_epoch.wrapping_add(1);
    }

    pub(super) fn clear(&self) {
        self.replace(&[]);
    }

    pub(super) fn auth_epoch(&self) -> u64 {
        self.state
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .auth_epoch
    }

    pub(super) fn cookies(&self, url: &Url) -> Option<HeaderValue> {
        self.state
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .jar
            .cookies(url)
    }

    pub(super) fn cookies_with_epoch(&self, url: &Url) -> (Option<HeaderValue>, u64) {
        let state = self.state.read().unwrap_or_else(PoisonError::into_inner);
        (state.jar.cookies(url), state.auth_epoch)
    }

    /// Applies response `Set-Cookie` headers only if no auth state transition
    /// happened while the request was in flight. Bumps `auth_epoch` if the
    /// response itself changes the authenticated user so older in-flight
    /// requests cannot clobber the new session.
    pub(super) fn set_cookies_for_epoch(
        &self,
        headers: &mut dyn Iterator<Item = &HeaderValue>,
        url: &Url,
        base_url: &Url,
        expected_epoch: u64,
    ) {
        let headers = headers.cloned().collect::<Vec<_>>();
        let mut state = self.state.write().unwrap_or_else(PoisonError::into_inner);
        if state.auth_epoch != expected_epoch {
            return;
        }
        let before_auth = authenticated_user_in(&state.jar, base_url);
        state.jar.set_cookies(&mut headers.iter(), url);
        for header in headers {
            if let Ok(header) = header.to_str() {
                Self::remember(&mut state.stored, header, url);
            }
        }
        if authenticated_user_in(&state.jar, base_url) != before_auth {
            state.auth_epoch = state.auth_epoch.wrapping_add(1);
        }
    }

    pub(super) fn authenticated_user_id(&self, base_url: &Url) -> Option<String> {
        let state = self.state.read().unwrap_or_else(PoisonError::into_inner);
        authenticated_user_in(&state.jar, base_url)
    }

    #[cfg(test)]
    pub(super) fn snapshot(&self) -> Vec<StoredCookie> {
        self.state
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .stored
            .iter()
            .map(|entry| entry.stored.clone())
            .collect()
    }

    /// Cookies worth keeping across restarts; excludes transient Anubis challenge tokens.
    pub(super) fn persistent_snapshot(&self) -> Vec<StoredCookie> {
        self.state
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .stored
            .iter()
            .filter(|entry| !is_anubis_cookie_name(&entry.identity.0))
            .map(|entry| entry.stored.clone())
            .collect()
    }

    pub(super) fn remove_anubis_cookies(&self) {
        let mut state = self.state.write().unwrap_or_else(PoisonError::into_inner);
        let before = state.stored.len();
        state
            .stored
            .retain(|entry| !is_anubis_cookie_name(&entry.identity.0));
        if state.stored.len() == before {
            return;
        }
        let jar = Arc::new(Jar::default());
        for entry in &state.stored {
            if let Ok(url) = Url::parse(&entry.stored.url) {
                jar.add_cookie_str(&entry.stored.header, &url);
            }
        }
        state.jar = jar;
    }
}

pub(super) fn is_anubis_cookie_header(header: &str) -> bool {
    header
        .split_once('=')
        .is_some_and(|(name, _)| is_anubis_cookie_name(&name.trim().to_ascii_lowercase()))
}

fn is_anubis_cookie_name(lower_name: &str) -> bool {
    lower_name.contains("anubis")
}

fn authenticated_user_in(jar: &Jar, base_url: &Url) -> Option<String> {
    let cookies = jar.cookies(base_url)?;
    let cookies = cookies.to_str().ok()?;
    let mut user_id = None;
    let mut has_password = false;
    for cookie in cookies.split(';') {
        let Some((name, value)) = cookie.trim().split_once('=') else {
            continue;
        };
        match name.trim() {
            "dle_user_id" if !value.trim().is_empty() => user_id = Some(value.trim().to_string()),
            "dle_password" if !value.trim().is_empty() => has_password = true,
            _ => {}
        }
    }
    has_password.then_some(user_id).flatten()
}

fn is_deleting_cookie(header: &str) -> bool {
    let mut parts = header.split(';');
    let Some((_, value)) = parts.next().and_then(|pair| pair.split_once('=')) else {
        return true;
    };
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("deleted") {
        return true;
    }
    for attribute in parts {
        if let Some((key, val)) = attribute.trim().split_once('=') {
            if key.trim().eq_ignore_ascii_case("max-age")
                && val.trim().parse::<i64>().is_ok_and(|age| age <= 0)
            {
                return true;
            }
        }
    }
    false
}

fn cookie_identity(header: &str, url: &Url) -> Option<(String, String, String)> {
    let mut parts = header.split(';');
    let name = parts.next()?.split_once('=')?.0.trim().to_ascii_lowercase();
    if name.is_empty() {
        return None;
    }
    let mut domain = url.host_str()?.to_ascii_lowercase();
    let mut path = "/".to_string();
    for attribute in parts {
        if let Some((key, value)) = attribute.trim().split_once('=') {
            match key.trim().to_ascii_lowercase().as_str() {
                "domain" => domain = value.trim().trim_start_matches('.').to_ascii_lowercase(),
                "path" => path = value.trim().to_string(),
                _ => {}
            }
        }
    }
    Some((name, domain, path))
}

#[cfg(test)]
mod tests {
    use super::super::OFFICIAL_MIRROR;
    use super::*;

    #[test]
    fn clearing_shared_jar_logs_out_every_clone() {
        let url = Url::parse(OFFICIAL_MIRROR).unwrap();
        let jar = Arc::new(SharedCookieJar::default());
        let clone = jar.clone();
        jar.add_cookie_str("dle_user_id=42; Domain=hdrzk.org; Path=/", &url);
        jar.add_cookie_str("dle_password=hash; Domain=hdrzk.org; Path=/", &url);
        assert!(clone.cookies(&url).is_some());

        jar.clear();

        assert!(jar.cookies(&url).is_none());
        assert!(clone.cookies(&url).is_none());
        assert!(jar.snapshot().is_empty());
    }

    #[test]
    fn deleted_and_expired_cookies_are_pruned_from_snapshot() {
        let url = Url::parse(OFFICIAL_MIRROR).unwrap();
        let jar = SharedCookieJar::default();
        jar.add_cookie_str("dle_user_id=42; Domain=hdrzk.org; Path=/", &url);
        jar.add_cookie_str("dle_password=hash; Domain=hdrzk.org; Path=/", &url);
        assert_eq!(jar.snapshot().len(), 2);

        jar.add_cookie_str(
            "dle_password=deleted; Max-Age=0; Domain=hdrzk.org; Path=/",
            &url,
        );
        assert_eq!(jar.snapshot().len(), 1);
        assert!(jar.snapshot()[0].header.contains("dle_user_id=42"));
    }
}
