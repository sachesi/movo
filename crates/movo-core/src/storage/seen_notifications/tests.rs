use super::SeenNotifications;
use std::collections::BTreeSet;

#[test]
fn seen_state_only_keeps_listed_targets() {
    let mut seen = SeenNotifications {
        urls: BTreeSet::from(["a".to_string(), "gone".to_string()]),
    };
    seen.urls.insert("b".to_string());
    seen.urls
        .retain(|url| ["a".to_string(), "b".to_string()].contains(url));

    assert!(seen.contains("a"));
    assert!(seen.contains("b"));
    assert!(!seen.contains("gone"));
}
