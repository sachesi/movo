use super::{Comment, ServerHistoryEntry, UserProfile};

/// The Android client reads these keys, so the wire names have to survive a
/// rename of the Rust fields behind them.
#[test]
fn boolean_fields_keep_the_key_the_client_reads() {
    let comment = Comment {
        id: "c1".to_string(),
        username: "User".to_string(),
        avatar_url: None,
        date: "Today".to_string(),
        text: "Hello".to_string(),
        has_spoiler: false,
        indent: 0,
        likes: 7,
        is_liked: true,
    };
    let comment = serde_json::to_value(&comment).unwrap();
    assert_eq!(comment["liked"], true);
    assert!(comment.get("is_liked").is_none());

    let profile = UserProfile {
        user_id: "42".to_string(),
        username: "User".to_string(),
        is_logged_in: true,
        is_vip: false,
        email: None,
        avatar_url: None,
        premium_days: None,
        is_session_persistent: true,
    };
    let profile = serde_json::to_value(&profile).unwrap();
    assert_eq!(profile["session_persistent"], true);
    assert!(profile.get("is_session_persistent").is_none());
}

#[test]
fn history_media_ids_must_be_positive() {
    let entry = |url: &str| ServerHistoryEntry {
        id: "save".to_string(),
        title: String::new(),
        url: url.to_string(),
        poster_url: None,
        info: None,
        additional_info: None,
        date: None,
        is_watched: false,
    };
    assert_eq!(entry("/films/42-title.html").media_id(), Some(42));
    assert_eq!(entry("/films/0-title.html").media_id(), None);
    assert_eq!(entry("/films/no-id.html").media_id(), None);
}
