use super::*;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn parses_notifications_and_premium_days() {
    let (groups, days) = parse_notifications(
        r#"
            <div class="b-tophead-premuser">Осталось 12 дней Продлить</div>
            <div class="b-seriesupdate__block"><div class="b-seriesupdate__block_date">Today развернуть</div><div class="tracked"><span class="season">Season 1</span><span class="cell-2">Episode 2</span><a class="b-seriesupdate__block_list_link" href="/series/42-show.html">Show</a></div></div>
        "#,
    );
    assert_eq!(days, Some(12));
    assert_eq!(groups[0].items[0].info, "Season 1 - Episode 2");
}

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

fn respond(stream: &mut TcpStream, headers: &str, body: &str) {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
}

#[tokio::test]
async fn login_requires_cookies_and_verified_profile() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut login, _) = listener.accept().unwrap();
        let login_request = read_request(&mut login);
        assert!(login_request.starts_with("POST /ajax/login/"));
        assert!(login_request.contains("name=\"login_name\""));
        assert!(login_request.contains("tester"));
        assert!(login_request.contains("name=\"login_password\""));
        respond(
                &mut login,
                "Content-Type: application/json\r\nSet-Cookie: dle_user_id=42; Path=/; HttpOnly\r\nSet-Cookie: dle_password=hash; Path=/; HttpOnly\r\n",
                r#"{"success":true}"#,
            );

        let (mut profile, _) = listener.accept().unwrap();
        let profile_request = read_request(&mut profile);
        assert!(profile_request.starts_with("GET /user/42"));
        assert!(profile_request.contains("dle_user_id=42"));
        assert!(profile_request.contains("dle_password=hash"));
        respond(
            &mut profile,
            "Content-Type: text/html\r\n",
            "<html><head><title>Tester</title></head><body><input id=\"email\"></body></html>",
        );
    });

    let session = RezkaSession::new_for_test(&base_url);
    let profile = login(&session, "tester", "password").await.unwrap();
    assert_eq!(profile.user_id, "42");
    assert_eq!(profile.username, "Tester");
    assert!(!profile.is_session_persistent);
    server.join().unwrap();
}

#[tokio::test]
async fn save_watch_accepts_provider_false_response_for_later_verification() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut request, _) = listener.accept().unwrap();
        let request_text = read_request(&mut request);
        assert!(request_text.starts_with("POST /ajax/send_save/"));
        // The provider's edge only lets the app-tagged multipart post through.
        let lower = request_text.to_ascii_lowercase();
        assert!(lower.contains("content-type: multipart/form-data"));
        assert!(lower.contains("x-hdrezka-android-app: 1"));
        for field in [
            "post_id\"\r\n\r\n7",
            "translator_id\"\r\n\r\n8",
            "season\"\r\n\r\n1",
            "episode\"\r\n\r\n2",
            "current_time\"\r\n\r\n1",
        ] {
            assert!(request_text.contains(field), "missing {field:?}");
        }
        assert!(!request_text.contains("name=\"duration\""));
        respond(
            &mut request,
            "Content-Type: application/json\r\n",
            r#"{"success":false}"#,
        );
    });

    let session = RezkaSession::new_for_test(&base_url);
    save_watch(&session, 7, 8, Some(1), Some(2)).await.unwrap();
    server.join().unwrap();
}

#[test]
fn account_parsers_reject_landing_page_and_parse_server_state() {
    assert!(
        parse_verified_profile("<html><head><title>HDRezka</title></head></html>", "42").is_err()
    );

    let categories = parse_favorites_categories(
        r#"<li class="b-favorites_content__cats_list_item" data-cat_id="3">
                <span class="name">Later</span><span class="num">2</span>
            </li>"#,
    );
    assert_eq!(categories[0].id, Some(3));
    assert_eq!(categories[0].count, 2);
    let history = parse_history(
        r#"<div class="b-videosaves__list_item"></div>
            <div class="b-videosaves__list_item watched-row">
                <a class="delete" data-id="save-7"></a>
                <div class="title"><a href="/films/7-test.html" data-cover_url="cover.jpg">Test</a></div>
                <div class="date">today</div>
            </div>"#,
    );
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, "save-7");
    assert!(history[0].is_watched);
}
