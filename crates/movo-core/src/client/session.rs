use super::anubis;
use super::anubis::AnubisSolution;
use crate::error::{ClientError, ErrorKind};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, REFERER, USER_AGENT};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use url::Url;

mod cookies;
mod credentials;
mod throttle;

use cookies::SharedCookieJar;
use throttle::Throttle;

pub(super) const DEFAULT_USER_AGENT: &str =
    "Mozilla/5.0 (Linux; Android 15; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/145.0.0.0 Safari/537.36";
pub const OFFICIAL_MIRROR: &str = "https://hdrzk.org";

/// Maximum time to wait for a TCP + TLS handshake before trying the next attempt.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// First retry waits this long; each further attempt doubles it.
const RETRY_BASE_DELAY: Duration = Duration::from_millis(300);

/// Upper bound of the random-ish spread added to every retry delay.
const RETRY_SPREAD_MS: u64 = 100;

/// Times a request turned away by the provider's limit is sent again. Each
/// resend waits for the throttle, so these are spread out.
const LIMIT_RESENDS: u32 = 3;

/// Maximum redirect hops followed for a single request.
const MAX_REDIRECTS: usize = 10;

/// Legacy HTTP-only static CDN host emitted by cleartext provider pages. Its
/// TLS certificate does not cover this hostname, while the HTTPS static host
/// serves the same asset paths.
const HTTP_ONLY_STATIC_PREFIX: &str = "https://static.rezka.cloud/";
const HTTPS_STATIC_PREFIX: &str = "https://static.hdrezka.ac/";

/// Ceiling on a single response body. The largest page the provider serves is
/// a detail page well under a megabyte; this only stops a broken or hostile
/// response from being read into memory without limit.
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

/// Per-host in-flight Anubis solves: one solve at a time per host so
/// concurrent challenges can't clobber each other's verification cookie in
/// the shared jar.
static ANUBIS_INFLIGHT: OnceLock<tokio::sync::Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>> =
    OnceLock::new();

#[derive(Clone)]
pub struct RezkaSession {
    /// Redirects are handled manually so Set-Cookie headers on 302 responses
    /// (including Anubis clearance cookies) are captured before following.
    client: reqwest::Client,
    cookie_jar: Arc<SharedCookieJar>,
    base_url: String,
    throttle: Arc<Throttle>,
}

impl Default for RezkaSession {
    fn default() -> Self {
        Self::new()
    }
}

impl RezkaSession {
    pub fn new() -> Self {
        #[cfg(feature = "test-provider")]
        if let Some(base_url) = std::env::var("MOVO_TEST_PROVIDER")
            .ok()
            .or_else(|| option_env!("MOVO_TEST_PROVIDER_BUILT_IN").map(str::to_string))
        {
            return Self::against(&base_url);
        }
        Self::new_for_base(
            OFFICIAL_MIRROR,
            Duration::from_secs(25),
            Throttle::provider(),
        )
    }

    #[cfg(feature = "test-provider")]
    pub(super) fn against(base_url: &str) -> Self {
        Self::new_for_base(base_url, Duration::from_secs(25), Throttle::unlimited())
    }

    #[cfg(test)]
    pub(super) fn new_for_test(base_url: &str) -> Self {
        Self::new_for_base(base_url, Duration::from_secs(25), Throttle::unlimited())
    }

    /// A session whose request timeout is short enough to exercise in a test,
    /// against a server that never answers.
    #[cfg(test)]
    pub(super) fn new_for_test_with_timeout(base_url: &str, timeout: Duration) -> Self {
        Self::new_for_base(base_url, timeout, Throttle::unlimited())
    }

    #[cfg(test)]
    pub(super) fn authenticate_for_test(&self, user_id: &str) {
        let url = Url::parse(&self.base_url).unwrap();
        self.cookie_jar
            .add_cookie_str(&format!("dle_user_id={user_id}; Path=/"), &url);
        self.cookie_jar
            .add_cookie_str("dle_password=hash; Path=/", &url);
    }

    fn new_for_base(base_url: &str, timeout: Duration, throttle: Throttle) -> Self {
        let cookie_jar = Arc::new(SharedCookieJar::default());
        let base = base_url.trim_end_matches('/').to_string();

        let headers = Self::default_headers();

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .connect_timeout(CONNECT_TIMEOUT.min(timeout))
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .gzip(true)
            .brotli(true)
            .build()
            .expect("Failed to build reqwest HTTP client");

        Self {
            client,
            cookie_jar,
            base_url: base,
            throttle: Arc::new(throttle),
        }
    }

    pub fn authenticated_user_id(&self) -> Option<String> {
        let url = Url::parse(&self.base_url).ok()?;
        self.cookie_jar.authenticated_user_id(&url)
    }

    pub(super) fn auth_epoch(&self) -> u64 {
        self.cookie_jar.auth_epoch()
    }

    pub(super) fn invalidate_auth(&self) {
        self.cookie_jar.clear();
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn resolve_url(&self, value: &str) -> String {
        if value.starts_with("http://") || value.starts_with("https://") {
            value.to_string()
        } else if value.starts_with("//") {
            format!("https:{value}")
        } else {
            format!(
                "{}/{}",
                self.base_url.trim_end_matches('/'),
                value.trim_start_matches('/')
            )
        }
    }

    /// Resolves a poster, avatar, or cover URL and upgrades cleartext `http://`
    /// to `https://` so release Android builds (which forbid cleartext traffic)
    /// can load it. Local test hosts stay plain HTTP under test builds.
    pub fn resolve_media_url(&self, value: &str) -> String {
        normalize_media_url(&self.resolve_url(value))
    }

    pub fn user_agent(&self) -> &'static str {
        DEFAULT_USER_AGENT
    }

    pub fn referer(&self) -> &str {
        &self.base_url
    }

    fn default_headers() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static(DEFAULT_USER_AGENT));
        headers.insert(ACCEPT, HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8"));
        headers.insert(
            ACCEPT_LANGUAGE,
            HeaderValue::from_static("ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7"),
        );
        headers.insert("X-Hdrezka-Android-App", HeaderValue::from_static("1"));
        headers.insert(
            "X-Hdrezka-Android-App-Version",
            HeaderValue::from_static("2.2.1"),
        );
        headers
    }

    /// Returns the active non-verification Anubis clearance token for `url`'s host, if any.
    fn anubis_clearance_token(&self, url: &str) -> Option<String> {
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
    async fn solve_anubis_challenge(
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
        let solution = anubis::extract_and_solve(&self.base_url, body, full_url)
            .await
            .map_err(|err| ClientError::new(ErrorKind::Provider, err))?;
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
        if let Ok(url) = Url::parse(full_url) {
            if let Some(host) = url.host_str() {
                let _ = host;
                pass_req = pass_req.header(
                    reqwest::header::COOKIE,
                    format!(
                        "{}={}",
                        super::anubis::VERIFICATION_COOKIE,
                        solution.challenge_id
                    ),
                );
            }
        }

        let resp = pass_req
            .send()
            .await
            .map_err(|e| Self::transport_error("Failed to send Anubis pass challenge", e))?;

        // Store any clearance cookies set on the (non-redirected) response.
        let cookie_url = Url::parse(&solution.pass_url)
            .or_else(|_| Url::parse(full_url))
            .unwrap_or_else(|_| Url::parse("https://localhost").expect("static url"));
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

    pub async fn get_html(&self, target_url: &str) -> Result<String, ClientError> {
        let full_url = if target_url.starts_with("http://") || target_url.starts_with("https://") {
            let parsed = Url::parse(target_url).map_err(|error| {
                ClientError::new(
                    ErrorKind::Other,
                    format!("Invalid provider URL {}: {}", target_url, error),
                )
            })?;
            format!(
                "{}{}{}",
                self.base_url,
                parsed.path(),
                parsed
                    .query()
                    .map(|query| format!("?{}", query))
                    .unwrap_or_default()
            )
        } else {
            format!("{}/{}", self.base_url, target_url.trim_start_matches('/'))
        };

        let mut last_err = None;
        for attempt in 0..3 {
            Self::back_off(attempt).await;

            match self.execute_get(&full_url).await {
                Ok(html) => return Ok(html),
                Err(AttemptError::Fatal(error)) => return Err(error),
                Err(AttemptError::Retryable(error)) => {
                    last_err = Some(error);
                }
            }
        }

        Err(last_err.unwrap_or_else(|| ClientError::new(ErrorKind::Network, "GET request failed")))
    }

    /// Turns a transport-level failure into a [`ClientError`] with an explicit
    /// kind instead of leaving it to be read back out of the message later:
    /// a timed-out request is [`ErrorKind::Timeout`], anything else that never
    /// reached the provider or never got a reply back is [`ErrorKind::Network`].
    fn transport_error(context: &str, error: reqwest::Error) -> ClientError {
        let kind = if error.is_timeout() {
            ErrorKind::Timeout
        } else {
            ErrorKind::Network
        };
        ClientError::new(kind, format!("{context}: {}", error.without_url()))
    }

    fn get_request(&self, full_url: &str) -> Result<reqwest::Request, ClientError> {
        self.client
            .get(full_url)
            .header(REFERER, &self.base_url)
            .build()
            .map_err(|e| Self::transport_error("HTTP GET request failed", e))
    }

    async fn execute_get(&self, full_url: &str) -> Result<String, AttemptError> {
        let prior_clearance = self.anubis_clearance_token(full_url);
        let (status, content_type, html) = self
            .exchange(
                full_url,
                |url| self.get_request(url),
                "HTTP GET request failed",
            )
            .await
            .map_err(AttemptError::Retryable)?;
        log::debug!(
            "GET {full_url} -> {} {content_type} ({} bytes)",
            status.as_u16(),
            html.len()
        );

        if anubis::is_challenge(&html) {
            log::info!(
                "Anubis challenge encountered on GET {}, solving PoW...",
                full_url
            );
            self.solve_anubis_challenge(&html, full_url, prior_clearance.as_deref())
                .await
                .map_err(AttemptError::Fatal)?;

            // Re-fetch the target URL now that the clearance cookie is stored
            let (status, content_type, final_html) = self
                .exchange(
                    full_url,
                    |url| self.get_request(url),
                    "Post-Anubis GET request failed",
                )
                .await
                .map_err(AttemptError::Retryable)?;
            if anubis::is_challenge(&final_html) {
                return Err(AttemptError::Retryable(ClientError::new(
                    ErrorKind::Provider,
                    "Anubis challenge persisted after solving",
                )));
            }
            return Self::require_success_attempt("GET", status, &content_type, final_html);
        }

        Self::require_success_attempt("GET", status, &content_type, html)
    }

    fn ajax_url(&self, endpoint: &str) -> String {
        let mut full_url = if endpoint.starts_with("http://") || endpoint.starts_with("https://") {
            endpoint.to_string()
        } else {
            format!("{}/{}", self.base_url, endpoint.trim_start_matches('/'))
        };
        let separator = if full_url.contains('?') { '&' } else { '?' };
        full_url.push(separator);
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        full_url.push_str(&format!("t={millis}"));
        full_url
    }

    /// Posts to an endpoint that can be repeated safely, retrying on failure.
    ///
    /// Only for requests whose effect does not depend on how many times the
    /// provider ran them: reads shaped as posts, and upserts. Anything that
    /// toggles or accumulates must use [`post_ajax_once`](Self::post_ajax_once).
    pub async fn post_ajax(
        &self,
        endpoint: &str,
        form_data: &[(&str, &str)],
    ) -> Result<String, ClientError> {
        let full_url = self.ajax_url(endpoint);

        let mut last_err = None;
        for attempt in 0..3 {
            Self::back_off(attempt).await;

            match self.execute_post(&full_url, form_data).await {
                Ok(resp) => return Ok(resp),
                Err(AttemptError::Fatal(error)) => return Err(error),
                Err(AttemptError::Retryable(error)) => {
                    last_err = Some(error);
                }
            }
        }

        Err(last_err.unwrap_or_else(|| ClientError::new(ErrorKind::Network, "POST request failed")))
    }

    /// Posts once, with no retry.
    ///
    /// The provider's toggle endpoints flip a flag rather than set it, and its
    /// rating endpoint records a vote. A request that reached the server and
    /// then failed on the way back — a 5xx from a proxy, a dropped connection
    /// mid-body — has already been applied, so a second attempt would flip the
    /// flag back or vote twice. Reporting the failure is the lesser harm.
    pub async fn post_ajax_once(
        &self,
        endpoint: &str,
        form_data: &[(&str, &str)],
    ) -> Result<String, ClientError> {
        self.execute_post(&self.ajax_url(endpoint), form_data)
            .await
            .map_err(AttemptError::into_error)
    }

    fn post_request(
        &self,
        full_url: &str,
        form_data: &[(&str, &str)],
    ) -> Result<reqwest::Request, ClientError> {
        self.client
            .post(full_url)
            .multipart(Self::multipart_form(form_data))
            .header(REFERER, &self.base_url)
            .build()
            .map_err(|e| Self::transport_error("HTTP POST request failed", e))
    }

    async fn execute_post(
        &self,
        full_url: &str,
        form_data: &[(&str, &str)],
    ) -> Result<String, AttemptError> {
        let prior_clearance = self.anubis_clearance_token(full_url);
        let (status, content_type, body) = self
            .exchange(
                full_url,
                |url| self.post_request(url, form_data),
                "HTTP POST request failed",
            )
            .await
            .map_err(AttemptError::Retryable)?;
        log::debug!(
            "POST {full_url} -> {} {content_type} ({} bytes): {}",
            status.as_u16(),
            body.len(),
            body.chars()
                .take(300)
                .collect::<String>()
                .replace('\n', " ")
        );

        if anubis::is_challenge(&body) {
            log::info!(
                "Anubis challenge encountered on POST {}, solving PoW...",
                full_url
            );
            self.solve_anubis_challenge(&body, full_url, prior_clearance.as_deref())
                .await
                .map_err(AttemptError::Fatal)?;

            // Retry original post after passing PoW
            let (status, content_type, body) = self
                .exchange(
                    full_url,
                    |url| self.post_request(url, form_data),
                    "Post-Anubis POST request failed",
                )
                .await
                .map_err(AttemptError::Retryable)?;
            if anubis::is_challenge(&body) {
                return Err(AttemptError::Retryable(ClientError::new(
                    ErrorKind::Provider,
                    "Anubis challenge persisted after solving",
                )));
            }
            return Self::require_success_attempt("POST", status, &content_type, body);
        }

        Self::require_success_attempt("POST", status, &content_type, body)
    }

    /// Sends the request `build` makes and reads the reply, keeping under the
    /// provider's request limit and sending it again when the limit turned
    /// it away anyway. Such a request never reached the site, so this holds
    /// even for posts that must not be repeated.
    async fn exchange(
        &self,
        full_url: &str,
        build: impl Fn(&str) -> Result<reqwest::Request, ClientError>,
        context: &str,
    ) -> Result<(reqwest::StatusCode, String, String), ClientError> {
        let mut resends = 0;
        loop {
            self.throttle.acquire().await;
            let response = self
                .send_following_redirects(full_url, &build, context)
                .await?;
            let reply = Self::read_response(response).await?;
            if resends == LIMIT_RESENDS || !throttle::is_refusal(reply.0, &reply.2) {
                return Ok(reply);
            }
            resends += 1;
            log::debug!("The provider's request limit turned away {full_url}; sending again");
            self.throttle.exhaust();
        }
    }

    async fn send_following_redirects(
        &self,
        initial_url: &str,
        build: &impl Fn(&str) -> Result<reqwest::Request, ClientError>,
        context: &str,
    ) -> Result<reqwest::Response, ClientError> {
        let base_url = Url::parse(&self.base_url).ok();
        let mut current_url = initial_url.to_string();
        let mut request = build(&current_url)?;
        for _ in 0..=MAX_REDIRECTS {
            let parsed_url = Url::parse(&current_url).ok();
            let request_epoch = if let Some(ref url) = parsed_url {
                let (cookie_header, epoch) = self.cookie_jar.cookies_with_epoch(url);
                if let Some(header) = cookie_header {
                    request
                        .headers_mut()
                        .insert(reqwest::header::COOKIE, header);
                }
                epoch
            } else {
                self.cookie_jar.auth_epoch()
            };
            let response = self
                .client
                .execute(request)
                .await
                .map_err(|e| Self::transport_error(context, e))?;
            if let (Some(url), Some(base)) = (&parsed_url, &base_url) {
                let mut set_cookies = response
                    .headers()
                    .get_all(reqwest::header::SET_COOKIE)
                    .iter()
                    .peekable();
                if set_cookies.peek().is_some() {
                    self.cookie_jar.set_cookies_for_epoch(
                        &mut set_cookies,
                        url,
                        base,
                        request_epoch,
                    );
                }
            }
            let Some(location) = redirect_location(&response) else {
                return Ok(response);
            };
            let next_url = resolve_redirect_url(&current_url, &location)?;
            let keep_method = matches!(
                response.status(),
                reqwest::StatusCode::TEMPORARY_REDIRECT | reqwest::StatusCode::PERMANENT_REDIRECT
            );
            request = if keep_method {
                build(&next_url)?
            } else {
                self.get_request(&next_url)?
            };
            current_url = next_url;
        }
        Err(ClientError::new(
            ErrorKind::Network,
            format!("{context}: exceeded {MAX_REDIRECTS} redirects"),
        ))
    }

    /// Waits before retry `attempt`, doubling each time and adding a little
    /// spread so that requests failing together do not retry in lockstep.
    /// Returns immediately for the first attempt.
    async fn back_off(attempt: u32) {
        if attempt == 0 {
            return;
        }
        let base = RETRY_BASE_DELAY * 2u32.pow(attempt - 1);
        tokio::time::sleep(base + Duration::from_millis(Self::retry_spread_ms())).await;
    }

    /// A 0..RETRY_SPREAD_MS value taken from the clock. The spread only has to
    /// break ties between concurrent callers, so the wall clock is enough and
    /// saves pulling in a random number generator.
    fn retry_spread_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|since| since.subsec_nanos() as u64 % RETRY_SPREAD_MS)
            .unwrap_or(0)
    }

    async fn read_response(
        response: reqwest::Response,
    ) -> Result<(reqwest::StatusCode, String, String), ClientError> {
        let status = response.status();
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("unknown")
            .chars()
            .take(80)
            .collect();
        let hint = response.content_length().map_or(0, |len| {
            usize::try_from(len)
                .unwrap_or(MAX_RESPONSE_BYTES)
                .min(MAX_RESPONSE_BYTES)
        });
        let mut body = Vec::with_capacity(hint);
        let mut response = response;
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| Self::transport_error("Failed to read HTTP response", error))?
        {
            if body.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
                return Err(ClientError::new(
                    ErrorKind::Network,
                    format!("HTTP response exceeded {} bytes", MAX_RESPONSE_BYTES),
                ));
            }
            body.extend_from_slice(&chunk);
        }
        // Matches what `Response::text` does: the provider labels pages UTF-8
        // and a stray byte should not lose the whole page.
        let body = String::from_utf8(body)
            .unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned());
        Ok((status, content_type, body))
    }

    fn require_success_attempt(
        operation: &str,
        status: reqwest::StatusCode,
        content_type: &str,
        body: String,
    ) -> Result<String, AttemptError> {
        Self::require_success(operation, status, content_type, body).map_err(|error| {
            let retryable = status.is_server_error()
                || status == reqwest::StatusCode::REQUEST_TIMEOUT
                || status == reqwest::StatusCode::TOO_MANY_REQUESTS;
            if retryable {
                AttemptError::Retryable(error)
            } else {
                AttemptError::Fatal(error)
            }
        })
    }

    fn require_success(
        operation: &str,
        status: reqwest::StatusCode,
        content_type: &str,
        body: String,
    ) -> Result<String, ClientError> {
        if status.is_success() {
            return Ok(body);
        }
        let kind = if body.trim().is_empty() {
            "empty"
        } else if content_type.contains("json") || body.trim_start().starts_with(['{', '[']) {
            "JSON"
        } else if content_type.contains("html") || body.trim_start().starts_with('<') {
            "HTML"
        } else {
            "text"
        };
        Err(ClientError::new(
            ErrorKind::Provider,
            format!(
                "{operation} failed: HTTP {}; content-type {content_type}; {kind} body ({} bytes)",
                status.as_u16(),
                body.len()
            ),
        ))
    }

    fn multipart_form(form_data: &[(&str, &str)]) -> reqwest::multipart::Form {
        form_data
            .iter()
            .fold(reqwest::multipart::Form::new(), |form, (name, value)| {
                form.text((*name).to_string(), (*value).to_string())
            })
    }
}

pub(super) fn normalize_media_url(url: &str) -> String {
    #[cfg(any(test, feature = "test-provider"))]
    if is_local_test_http(url) {
        return url.to_string();
    }
    let https = url
        .strip_prefix("http://")
        .map(|rest| format!("https://{rest}"))
        .or_else(|| url.strip_prefix("//").map(|rest| format!("https://{rest}")))
        .unwrap_or_else(|| url.to_string());
    if let Some(rest) = https.strip_prefix(HTTP_ONLY_STATIC_PREFIX) {
        return format!("{HTTPS_STATIC_PREFIX}{rest}");
    }
    https
}

#[cfg(any(test, feature = "test-provider"))]
fn is_local_test_http(url: &str) -> bool {
    url.starts_with("http://127.0.0.1")
        || url.starts_with("http://10.0.2.2")
        || url.starts_with("http://localhost")
}

fn redirect_location(response: &reqwest::Response) -> Option<String> {
    if !matches!(
        response.status(),
        reqwest::StatusCode::MOVED_PERMANENTLY
            | reqwest::StatusCode::FOUND
            | reqwest::StatusCode::SEE_OTHER
            | reqwest::StatusCode::TEMPORARY_REDIRECT
            | reqwest::StatusCode::PERMANENT_REDIRECT
    ) {
        return None;
    }
    response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn resolve_redirect_url(current: &str, location: &str) -> Result<String, ClientError> {
    let base = Url::parse(current).map_err(|error| {
        ClientError::new(
            ErrorKind::Other,
            format!("Invalid redirect base URL {current}: {error}"),
        )
    })?;
    let mut target = base.join(location).map_err(|error| {
        ClientError::new(
            ErrorKind::Network,
            format!("Invalid redirect Location {location:?}: {error}"),
        )
    })?;
    if !matches!(target.scheme(), "http" | "https") {
        return Err(ClientError::new(
            ErrorKind::Network,
            format!("Refused redirect to unsupported scheme {}", target.scheme()),
        ));
    }
    // Never follow an HTTPS-to-HTTP downgrade: it leaks session cookies and
    // makes the provider emit cleartext static CDN hosts with invalid TLS certs.
    if base.scheme() == "https" && target.scheme() == "http" {
        let _ = target.set_scheme("https");
    }
    Ok(target.into())
}

enum AttemptError {
    Retryable(ClientError),
    Fatal(ClientError),
}

impl AttemptError {
    fn into_error(self) -> ClientError {
        match self {
            Self::Retryable(error) | Self::Fatal(error) => error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};

    /// Reads one request off `stream` and answers with `status`, so the caller
    /// sees a server that replied but did not succeed.
    fn refuse(stream: &mut TcpStream, status: &str) {
        let mut buffer = [0; 4096];
        let _ = stream.read(&mut buffer);
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
        );
    }

    /// Accepts exactly `count` requests, refusing each, and returns how many
    /// actually arrived.
    fn refusing_server(listener: TcpListener, count: usize) -> std::thread::JoinHandle<usize> {
        std::thread::spawn(move || {
            let mut seen = 0;
            for _ in 0..count {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                seen += 1;
                refuse(&mut stream, "502 Bad Gateway");
            }
            seen
        })
    }

    #[test]
    fn official_provider_and_headers_match_the_site() {
        let session = RezkaSession::new();
        assert_eq!(session.base_url(), OFFICIAL_MIRROR);
        let headers = RezkaSession::default_headers();
        assert_eq!(headers["X-Hdrezka-Android-App"], "1");
        assert_eq!(headers["X-Hdrezka-Android-App-Version"], "2.2.1");
    }

    #[test]
    fn clearing_session_invalidates_every_clone() {
        let session = RezkaSession::new();
        let clone = session.clone();
        let generation = session.auth_epoch();

        session.invalidate_auth();

        assert_eq!(session.auth_epoch(), generation + 1);
        assert_eq!(clone.auth_epoch(), generation + 1);
    }

    /// A toggle the provider already applied must not be sent again just
    /// because the reply was lost; a second POST would flip it back.
    #[tokio::test]
    async fn a_failed_toggle_post_is_not_repeated() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let server = refusing_server(listener, 1);

        let session = RezkaSession::new_for_test(&base_url);
        let error = session
            .post_ajax_once("engine/ajax/cdn_saves_view.php", &[("id", "7")])
            .await
            .unwrap_err();

        assert!(error.message.contains("HTTP 502"), "{error}");
        assert_eq!(error.kind, crate::error::ErrorKind::Provider);
        assert_eq!(server.join().unwrap(), 1);
    }

    /// Answers the first request with the page the provider's request limit
    /// sends, and the second with a success; returns how many arrived.
    fn limited_once_server(listener: TcpListener) -> std::thread::JoinHandle<usize> {
        const REFUSAL: &str = "<html>\r\n<head><title>404 Not Found</title></head>\r\n<body>\r\n\
            <center><h1>404 Not Found</h1></center>\r\n<hr><center>nginx</center>\r\n</body>\r\n</html>";
        std::thread::spawn(move || {
            let mut seen = 0;
            for (status, body) in [("404 Not Found", REFUSAL), ("200 OK", "{}")] {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                seen += 1;
                let mut buffer = [0; 4096];
                let _ = stream.read(&mut buffer);
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
            seen
        })
    }

    /// The limit turns a request away before the site sees it, so even a
    /// post that must not be repeated goes out again.
    #[tokio::test]
    async fn a_request_the_limit_turned_away_is_sent_again() {
        for post in [false, true] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let base_url = format!("http://{}", listener.local_addr().unwrap());
            let server = limited_once_server(listener);

            let session = RezkaSession::new_for_test(&base_url);
            let reply = if post {
                session
                    .post_ajax_once("engine/ajax/cdn_saves_view.php", &[("id", "7")])
                    .await
            } else {
                session.get_html("new/").await
            };

            assert_eq!(reply.unwrap(), "{}");
            assert_eq!(server.join().unwrap(), 2);
        }
    }

    /// Repeatable posts keep their retries: the provider drops requests often
    /// enough that a single attempt would show avoidable failures.
    #[tokio::test]
    async fn a_repeatable_post_is_retried_three_times() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let server = refusing_server(listener, 3);

        let session = RezkaSession::new_for_test(&base_url);
        let error = session
            .post_ajax("ajax/get_cdn_series/", &[("id", "7")])
            .await
            .unwrap_err();

        assert!(error.message.contains("HTTP 502"), "{error}");
        assert_eq!(server.join().unwrap(), 3);
    }

    /// A request that outlives the client's timeout is reported with
    /// `ErrorKind::Timeout` directly, not by reading the message back through
    /// `classify`.
    #[tokio::test]
    async fn a_request_timeout_carries_the_timeout_kind() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        // Accept the connection and never answer it, so the client's own
        // timeout is what ends the request.
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            std::thread::sleep(Duration::from_millis(1500));
            drop(stream);
        });

        let session = RezkaSession::new_for_test_with_timeout(&base_url, Duration::from_millis(50));
        let error = session.get_html("/").await.unwrap_err();

        assert_eq!(error.kind, crate::error::ErrorKind::Timeout);
        server.join().unwrap();
    }

    #[test]
    fn retry_delays_grow_and_stay_within_their_spread() {
        assert!(RezkaSession::retry_spread_ms() < RETRY_SPREAD_MS);
        assert_eq!(RETRY_BASE_DELAY * 2u32.pow(1), Duration::from_millis(600));
    }

    #[test]
    fn http_error_description_is_sanitized() {
        let error = RezkaSession::require_success(
            "POST",
            reqwest::StatusCode::UNAUTHORIZED,
            "application/json",
            r#"{"token":"do-not-leak"}"#.to_string(),
        )
        .unwrap_err();

        assert!(error.message.contains("HTTP 401"));
        assert!(error.message.contains("content-type application/json"));
        assert!(error.message.contains("JSON body"));
        assert!(!error.message.contains("do-not-leak"));
        assert_eq!(error.kind, crate::error::ErrorKind::Provider);
    }

    #[test]
    fn media_urls_are_resolved_and_upgraded_to_https() {
        let session = RezkaSession::new();
        assert_eq!(
            session.resolve_media_url("http://statichdrezka.ac/poster.jpg"),
            "https://statichdrezka.ac/poster.jpg"
        );
        assert_eq!(
            session.resolve_media_url("http://static.rezka.cloud/i/2026/12/10/poster.jpg"),
            "https://static.hdrezka.ac/i/2026/12/10/poster.jpg"
        );
        assert_eq!(
            session.resolve_media_url("https://static.rezka.cloud/i/2026/12/10/poster.jpg"),
            "https://static.hdrezka.ac/i/2026/12/10/poster.jpg"
        );
        assert_eq!(
            session.resolve_media_url("/uploads/poster.jpg"),
            format!("{OFFICIAL_MIRROR}/uploads/poster.jpg")
        );
        assert_eq!(
            session.resolve_media_url("//cdn.example.org/p.jpg"),
            "https://cdn.example.org/p.jpg"
        );
    }

    #[test]
    fn redirects_from_https_never_downgrade_to_http() {
        assert_eq!(
            resolve_redirect_url("https://hdrzk.org/new", "http://hdrzk.org/new/").unwrap(),
            "https://hdrzk.org/new/"
        );
        assert_eq!(
            resolve_redirect_url(
                "https://hdrzk.org/new?filter=popular",
                "/new/?filter=popular"
            )
            .unwrap(),
            "https://hdrzk.org/new/?filter=popular"
        );
        assert!(resolve_redirect_url("https://hdrzk.org/new", "javascript:alert(1)").is_err());
    }

    #[tokio::test]
    async fn follows_redirect_and_preserves_cookies() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut first, _) = listener.accept().unwrap();
            let mut buf = [0; 4096];
            let _ = first.read(&mut buf);
            let _ = write!(
                first,
                "HTTP/1.1 301 Moved Permanently\r\nLocation: /new/\r\nSet-Cookie: hop=1; Path=/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            drop(first);

            let (mut second, _) = listener.accept().unwrap();
            let n = second.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            assert!(req.starts_with("GET /new/ "));
            assert!(req.contains("hop=1"), "expected cookie on redirect: {req}");
            let _ = write!(
                second,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
            );
        });

        let session = RezkaSession::new_for_test(&base_url);
        assert_eq!(session.get_html("new").await.unwrap(), "ok");
        server.join().unwrap();
    }

    #[tokio::test]
    async fn stale_anubis_clearance_is_replaced_when_challenged_again() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let challenge_html = r#"<html><script id="anubis_challenge" type="application/json">{"rules":{"algorithm":"fast","difficulty":1},"challenge":{"id":"cid-1","randomData":"seed"}}</script></html>"#;

        let server = std::thread::spawn(move || {
            for _ in 0..3 {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let mut buf = [0; 4096];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).into_owned();
                if req.starts_with("GET /.within.website/x/cmd/anubis/api/pass-challenge") {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 302 Found\r\nLocation: /user/42/\r\nSet-Cookie: techaro.lol-anubis-auth=fresh; Path=/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    );
                } else if req.contains("techaro.lol-anubis-auth=fresh") {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
                    );
                } else {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{challenge_html}",
                        challenge_html.len()
                    );
                }
            }
        });

        let session = RezkaSession::new_for_test(&base_url);
        let url = Url::parse(&base_url).unwrap();
        session
            .cookie_jar
            .add_cookie_str("techaro.lol-anubis-auth=stale; Path=/", &url);

        assert_eq!(session.get_html("user/42/").await.unwrap(), "ok");
        server.join().unwrap();
    }

    #[tokio::test]
    async fn persistent_anubis_challenge_fails_instead_of_returning_challenge_html() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let challenge_html = r#"<html><script id="anubis_challenge" type="application/json">{"rules":{"algorithm":"fast","difficulty":1},"challenge":{"id":"cid-2","randomData":"seed2"}}</script></html>"#;

        let server = std::thread::spawn(move || {
            for _ in 0..9 {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                let mut buf = [0; 4096];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).into_owned();
                if req.starts_with("GET /.within.website/x/cmd/anubis/api/pass-challenge") {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 302 Found\r\nLocation: /user/42/\r\nSet-Cookie: techaro.lol-anubis-auth=rejected; Path=/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    );
                } else {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{challenge_html}",
                        challenge_html.len()
                    );
                }
            }
        });

        let session = RezkaSession::new_for_test(&base_url);
        let error = session.get_html("user/42/").await.unwrap_err();
        assert_eq!(error.kind, crate::error::ErrorKind::Provider);
        assert!(error.message.contains("Anubis"), "{error}");
        server.join().unwrap();
    }

    #[tokio::test]
    async fn anonymous_response_cannot_delete_cookies_restored_while_in_flight() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let (req_tx, req_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();

        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0; 4096];
            let _ = stream.read(&mut buf);
            req_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\n\
                 Content-Type: text/html\r\n\
                 Set-Cookie: dle_user_id=deleted; expires=Thu, 01-Jan-1970 00:00:01 GMT; Max-Age=0; path=/\r\n\
                 Set-Cookie: dle_password=deleted; expires=Thu, 01-Jan-1970 00:00:01 GMT; Max-Age=0; path=/\r\n\
                 Content-Length: 2\r\n\
                 Connection: close\r\n\r\nok"
            );
        });

        let source = RezkaSession::new_for_test(&base_url);
        source.authenticate_for_test("42");
        let secret = source.export_session().unwrap();

        let session = RezkaSession::new_for_test(&base_url);
        let bg_session = session.clone();
        let home_task = tokio::spawn(async move { bg_session.get_html("").await });

        // Wait until the anonymous startup request is in flight, then restore the session.
        req_rx.await.unwrap();
        assert_eq!(session.import_session(&secret).unwrap(), "42");

        // Let the stale anonymous response arrive with Set-Cookie: dle_user_id=deleted.
        release_tx.send(()).unwrap();
        assert_eq!(home_task.await.unwrap().unwrap(), "ok");
        assert_eq!(session.authenticated_user_id().as_deref(), Some("42"));
        server.join().unwrap();
    }

    #[tokio::test]
    async fn anonymous_response_cannot_delete_cookies_from_concurrent_login() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let (anon_tx, anon_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();

        let server = std::thread::spawn(move || {
            let (mut anon_stream, _) = listener.accept().unwrap();
            let mut buf = [0; 4096];
            let _ = anon_stream.read(&mut buf);
            anon_tx.send(()).unwrap();

            let (mut login_stream, _) = listener.accept().unwrap();
            let _ = login_stream.read(&mut buf);
            let _ = write!(
                login_stream,
                "HTTP/1.1 200 OK\r\n\
                 Content-Type: application/json\r\n\
                 Set-Cookie: dle_user_id=42; Path=/; HttpOnly\r\n\
                 Set-Cookie: dle_password=hash; Path=/; HttpOnly\r\n\
                 Content-Length: 16\r\n\
                 Connection: close\r\n\r\n{{\"success\":true}}"
            );
            drop(login_stream);

            release_rx.recv().unwrap();
            let _ = write!(
                anon_stream,
                "HTTP/1.1 200 OK\r\n\
                 Content-Type: text/html\r\n\
                 Set-Cookie: dle_user_id=deleted; Max-Age=0; path=/\r\n\
                 Set-Cookie: dle_password=deleted; Max-Age=0; path=/\r\n\
                 Content-Length: 2\r\n\
                 Connection: close\r\n\r\nok"
            );
        });

        let session = RezkaSession::new_for_test(&base_url);
        let bg_session = session.clone();
        let home_task = tokio::spawn(async move { bg_session.get_html("").await });

        anon_rx.await.unwrap();
        let reply = session
            .post_ajax(
                "ajax/login/",
                &[("login_name", "u"), ("login_password", "p")],
            )
            .await
            .unwrap();
        assert!(reply.contains("true"));
        assert_eq!(session.authenticated_user_id().as_deref(), Some("42"));

        release_tx.send(()).unwrap();
        assert_eq!(home_task.await.unwrap().unwrap(), "ok");
        assert_eq!(session.authenticated_user_id().as_deref(), Some("42"));
        server.join().unwrap();
    }

    #[tokio::test]
    async fn redirect_loop_stops_after_max_redirects() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let expected_hits = MAX_REDIRECTS + 1;
        let server = std::thread::spawn(move || {
            let mut hits = 0;
            for _ in 0..expected_hits {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                hits += 1;
                let mut buf = [0; 4096];
                let _ = stream.read(&mut buf);
                let _ = write!(
                    stream,
                    "HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
            }
            hits
        });

        let session = RezkaSession::new_for_test(&base_url);
        let error = session
            .post_ajax_once("loop", &[("k", "v")])
            .await
            .unwrap_err();

        assert_eq!(error.kind, crate::error::ErrorKind::Network);
        assert!(error.message.contains("exceeded"), "{error}");
        assert_eq!(server.join().unwrap(), expected_hits);
    }

    #[tokio::test]
    async fn response_with_invalid_utf8_replaces_stray_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0; 4096];
            let _ = stream.read(&mut buf);
            let payload = b"hi \xff ok";
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                payload.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(payload);
        });

        let session = RezkaSession::new_for_test(&base_url);
        assert_eq!(session.get_html("page").await.unwrap(), "hi \u{FFFD} ok");
        server.join().unwrap();
    }
}
