use super::anubis;
use crate::error::{ClientError, ErrorKind};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, REFERER, USER_AGENT};
use std::sync::Arc;
use std::time::Duration;
use url::Url;

mod anubis_flow;
mod cookies;
mod credentials;
#[cfg(test)]
mod tests;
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
