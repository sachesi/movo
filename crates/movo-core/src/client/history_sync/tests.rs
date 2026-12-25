use super::history_entry_matches;
use crate::client::auth;
use crate::client::test_support::{authenticated_test_client, read_request, respond};
use std::net::TcpListener;

fn history_row(watched: bool) -> String {
    format!(
        r#"<div class="b-videosaves__list_item"></div><div class="b-videosaves__list_item{}"><button class="delete" data-id="saved"></button><div class="title"><a href="/films/7-test.html">Test</a></div></div>"#,
        if watched { " watched-row" } else { "" }
    )
}

#[tokio::test]
async fn save_watch_accepts_provider_false_after_readback() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut save, _) = listener.accept().unwrap();
        assert!(read_request(&mut save).starts_with("POST /ajax/send_save/"));
        respond(&mut save, "application/json", r#"{"success":false}"#);
        let (mut history, _) = listener.accept().unwrap();
        assert!(read_request(&mut history).starts_with("GET /continue/"));
        respond(
            &mut history,
            "text/html",
            r#"<div class="b-videosaves__list_item"></div><div class="b-videosaves__list_item"><button class="delete" data-id="saved"></button><div class="title"><a href="/films/7-test.html">Test</a></div></div>"#,
        );
    });

    authenticated_test_client(&base_url)
        .save_watch(7, 8, None, None)
        .await
        .unwrap();
    server.join().unwrap();
}

#[test]
fn episode_history_matching_does_not_accept_a_different_labelled_episode() {
    let mut entry = auth::parse_history(&history_row(false)).pop().unwrap();
    entry.info = Some("Season 1 - Episode 2".to_string());
    assert!(history_entry_matches(&entry, 7, Some(1), Some(2)));
    assert!(!history_entry_matches(&entry, 7, Some(1), Some(3)));
}

#[test]
fn episode_history_matching_accepts_provider_label_order() {
    let mut entry = auth::parse_history(&history_row(false)).pop().unwrap();
    entry.info = Some("1 сезон, 2 серия".to_string());
    assert!(history_entry_matches(&entry, 7, Some(1), Some(2)));
    assert!(!history_entry_matches(&entry, 7, Some(1), Some(3)));

    entry.info = Some("Сезон 1, эпизод 2".to_string());
    assert!(history_entry_matches(&entry, 7, Some(1), Some(2)));
    assert!(!history_entry_matches(&entry, 7, Some(1), Some(3)));
}

/// The toggle endpoint is posted once and never retried, so success is
/// decided by reading the account back rather than by the reply alone.
#[tokio::test]
async fn watched_mutation_is_confirmed_by_reading_the_account_back() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut before, _) = listener.accept().unwrap();
        read_request(&mut before);
        respond(&mut before, "text/html", &history_row(false));
        let (mut toggle, _) = listener.accept().unwrap();
        assert!(read_request(&mut toggle).starts_with("POST /engine/ajax/cdn_saves_view.php"));
        respond(&mut toggle, "application/json", r#"{"success":true}"#);
        let (mut after, _) = listener.accept().unwrap();
        read_request(&mut after);
        respond(&mut after, "text/html", &history_row(true));
    });

    authenticated_test_client(&base_url)
        .set_history_watched("saved", true)
        .await
        .unwrap();
    server.join().unwrap();
}

/// A reply claiming success that the account does not actually reflect is
/// reported as a failure rather than posted a second time.
#[tokio::test]
async fn watched_mutation_reports_a_state_the_account_did_not_take() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut before, _) = listener.accept().unwrap();
        read_request(&mut before);
        respond(&mut before, "text/html", &history_row(false));
        let (mut toggle, _) = listener.accept().unwrap();
        assert!(read_request(&mut toggle).starts_with("POST /engine/ajax/cdn_saves_view.php"));
        respond(&mut toggle, "application/json", r#"{"success":true}"#);
        let (mut after, _) = listener.accept().unwrap();
        read_request(&mut after);
        respond(&mut after, "text/html", &history_row(false));
    });

    let error = authenticated_test_client(&base_url)
        .set_history_watched("saved", true)
        .await
        .unwrap_err();

    assert!(error.message.contains("did not confirm"), "{error}");
    server.join().unwrap();
}

#[tokio::test]
async fn save_watch_rejects_invalid_ids_without_a_request() {
    let client = authenticated_test_client("https://example.test");
    assert!(client.save_watch(0, 8, None, None).await.is_err());
    assert!(client.save_watch(7, 0, None, None).await.is_err());
}

#[tokio::test]
async fn history_rejects_a_non_history_landing_page() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut request, _) = listener.accept().unwrap();
        assert!(read_request(&mut request).starts_with("GET /continue/"));
        respond(
            &mut request,
            "text/html",
            "<html><body>Landing page</body></html>",
        );
    });

    assert!(authenticated_test_client(&base_url)
        .fetch_history()
        .await
        .is_err());
    server.join().unwrap();
}
