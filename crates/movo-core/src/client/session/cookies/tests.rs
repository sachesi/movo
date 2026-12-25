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
