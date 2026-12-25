use super::*;
use crate::client::test_support::authenticated_test_client;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn read_request(stream: &mut TcpStream) -> String {
    let mut request = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        let read = stream.read(&mut buffer).unwrap();
        if read == 0 {
            break;
        }
        request.extend_from_slice(&buffer[..read]);
        let Some(headers_end) = request.windows(4).position(|part| part == b"\r\n\r\n") else {
            continue;
        };
        let headers = String::from_utf8_lossy(&request[..headers_end]);
        let content_length = headers
            .lines()
            .find_map(|line| {
                line.split_once(':').and_then(|(name, value)| {
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())
                        .flatten()
                })
            })
            .unwrap_or(0);
        if request.len() >= headers_end + 4 + content_length {
            break;
        }
    }
    String::from_utf8(request).unwrap()
}

fn respond(stream: &mut TcpStream, content_type: &str, body: &str) {
    write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
}

#[tokio::test]
async fn favorite_mutation_converges_to_desired_server_state() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut before, _) = listener.accept().unwrap();
        assert!(read_request(&mut before).starts_with("GET /films/7-test.html"));
        respond(
            &mut before,
            "text/html",
            r#"<h1 class="b-post__title">Test</h1><div class="hd-label-row"><input value="3"></div>"#,
        );
        let (mut toggle, _) = listener.accept().unwrap();
        assert!(read_request(&mut toggle).starts_with("POST /ajax/favorites/"));
        respond(&mut toggle, "application/json", r#"{"success":true}"#);
        let (mut after, _) = listener.accept().unwrap();
        read_request(&mut after);
        respond(
            &mut after,
            "text/html",
            r#"<h1 class="b-post__title">Test</h1><div class="hd-label-row"><input value="3" checked></div>"#,
        );
    });
    let url = format!("{base_url}/films/7-test.html");

    authenticated_test_client(&base_url)
        .set_favorite(&url, 7, 3, true)
        .await
        .unwrap();
    server.join().unwrap();
}

#[test]
fn cleared_session_invalidates_user_and_account_generation() {
    let client = authenticated_test_client("https://example.com");
    client
        .account
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .generation = 7;
    let generation = client.account_generation();
    assert!(client.user().is_some());

    client.session.invalidate_auth();

    assert!(client.user().is_none());
    assert_ne!(client.account_generation(), generation);
}

#[test]
fn hidden_countries_drop_listings_by_their_info_line() {
    let client = RezkaClient::new();
    let item = |info: &str| MediaItem {
        id: 1,
        title: String::new(),
        orig_title: None,
        url: String::new(),
        poster_url: None,
        year: None,
        category: None,
        rating: None,
        info: Some(info.to_string()),
    };
    let items = || {
        vec![
            item("2019, США, Боевики"),
            item("2021, Россия, Драмы"),
            item("2020, Великобритания, Комедии"),
        ]
    };

    assert_eq!(client.shown(items()).len(), 3);
    // Named in another language than the listing, and by code.
    client.set_hidden_countries(models::parse_country_list(" Росія ,, gb"));
    let shown = client.shown(items());
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].info.as_deref(), Some("2019, США, Боевики"));
}
