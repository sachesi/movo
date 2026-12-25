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
