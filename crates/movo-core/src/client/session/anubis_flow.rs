use super::super::anubis::{self, AnubisSolution};
use super::RezkaSession;
use crate::error::{ClientError, ErrorKind};
use reqwest::header::REFERER;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use url::Url;

/// Per-host in-flight Anubis solves: one solve at a time per host so
/// concurrent challenges can't clobber each other's verification cookie in
/// the shared jar.
static ANUBIS_INFLIGHT: OnceLock<tokio::sync::Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>> =
    OnceLock::new();

impl RezkaSession {
    /// Returns the active non-verification Anubis clearance token for `url`'s host, if any.
    pub(super) fn anubis_clearance_token(&self, url: &str) -> Option<String> {
        let parsed = Url::parse(url).ok()?;
        let header_val = self.cookie_jar.cookies(&parsed)?;
        let header_str = header_val.to_str().ok()?;
        let mut tokens: Vec<&str> = header_str
            .split(';')
            .map(str::trim)
            .filter(|pair| {
                pair.split_once('=').is_some_and(|(name, value)| {
                    let name = name.trim();
                    name.contains("anubis")
                        && !name.contains("verification")
                        && !value.trim().is_empty()
                })
            })
            .collect();
        if tokens.is_empty() {
            return None;
        }
        tokens.sort_unstable();
        Some(tokens.join(";"))
    }

    fn has_anubis_clearance(&self, url: &str) -> bool {
        self.anubis_clearance_token(url).is_some()
    }

    /// Solves the Anubis challenge embedded in `body` for `full_url` and stores
    /// the clearance cookie. Serialized per host; short-circuits only when
    /// another task obtained a clearance cookie newer than `rejected_clearance`.
    pub(super) async fn solve_anubis_challenge(
        &self,
        body: &str,
        full_url: &str,
        rejected_clearance: Option<&str>,
    ) -> Result<(), ClientError> {
        let has_fresh_clearance = || {
            self.anubis_clearance_token(full_url)
                .is_some_and(|token| Some(token.as_str()) != rejected_clearance)
        };
        if has_fresh_clearance() {
            return Ok(());
        }

        let host = Url::parse(full_url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_string()))
            .unwrap_or_default();

        let map = ANUBIS_INFLIGHT.get_or_init(|| tokio::sync::Mutex::new(HashMap::new()));
        let host_lock = {
            let mut guard = map.lock().await;
            guard
                .entry(host.clone())
                .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(())))
                .clone()
        };
        let _guard = host_lock.lock().await;

        // Re-check under the lock: another task may have solved it meanwhile.
        if has_fresh_clearance() {
            return Ok(());
        }

        // Drop any rejected clearance cookie before solving so pass_anubis verifies a fresh one.
        self.cookie_jar.remove_anubis_cookies();
        log::info!("Anubis challenge encountered for {}, solving...", full_url);
        let solution = anubis::extract_and_solve(&self.base_url, body, full_url).await?;
        self.pass_anubis(&solution, full_url).await
    }

    /// Sends the pass-challenge request. Redirects are NOT followed, because
    /// following the 302 would hide the Set-Cookie header. Only the
    /// verification cookie is echoed; any clearance Set-Cookie is captured and
    /// stored in the jar manually.
    async fn pass_anubis(
        &self,
        solution: &AnubisSolution,
        full_url: &str,
    ) -> Result<(), ClientError> {
        let mut pass_req = self
            .client
            .get(&solution.pass_url)
            .query(&[
                ("id", solution.challenge_id.as_str()),
                ("redir", &solution.redir_url),
                ("elapsedTime", &solution.elapsed_ms.to_string()),
            ])
            .header(REFERER, full_url);
        if !solution.hash.is_empty() {
            pass_req = pass_req.query(&[
                ("response", solution.hash.as_str()),
                ("nonce", &solution.nonce.to_string()),
            ]);
        }
        // Echo ONLY the bare verification cookie and no others; Domain/Path
        // attributes do not belong in the Cookie header value.
        if Url::parse(full_url)
            .ok()
            .and_then(|url| url.host_str().map(|_| ()))
            .is_some()
        {
            pass_req = pass_req.header(
                reqwest::header::COOKIE,
                format!("{}={}", anubis::VERIFICATION_COOKIE, solution.challenge_id),
            );
        }

        let resp = pass_req
            .send()
            .await
            .map_err(|e| Self::transport_error("Failed to send Anubis pass challenge", e))?;

        // Store any clearance cookies set on the (non-redirected) response.
        let cookie_url = resolve_cookie_url(&solution.pass_url, full_url)?;
        for header in resp.headers().get_all(reqwest::header::SET_COOKIE) {
            if let Ok(val) = header.to_str() {
                self.cookie_jar.add_cookie_str(val, &cookie_url);
            }
        }
        if !self.has_anubis_clearance(full_url) {
            return Err(ClientError::new(
                ErrorKind::Provider,
                format!(
                    "Anubis clearance cookie not obtained after solving for {}",
                    full_url
                ),
            ));
        }
        Ok(())
    }
}

pub(super) fn resolve_cookie_url(pass_url: &str, full_url: &str) -> Result<Url, ClientError> {
    Url::parse(pass_url)
        .or_else(|_| Url::parse(full_url))
        .map_err(|error| {
            ClientError::new(
                ErrorKind::Provider,
                format!("Invalid Anubis cookie URL ({pass_url}): {error}"),
            )
        })
}
