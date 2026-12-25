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
