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

#[test]
fn resolve_cookie_url_rejects_unparseable_urls_without_localhost_fallback() {
    let err = super::anubis_flow::resolve_cookie_url("not a url", "still invalid")
        .expect_err("invalid Anubis URLs must fail fast");
    assert_eq!(err.kind, crate::error::ErrorKind::Provider);

    let fallback =
        super::anubis_flow::resolve_cookie_url("relative/pass", "https://hdrzk.org/films/")
            .expect("falls back to valid full_url");
    assert_eq!(fallback.as_str(), "https://hdrzk.org/films/");
}
