use super::{UiLanguage, language_from_env};

#[test]
fn resolves_english_and_plural_messages() {
    assert_eq!(tr!("nav-home"), "Home");
    assert_eq!(tr!("titles-count", count = 1_usize), "1 title");
    assert_eq!(tr!("titles-count", count = 5_usize), "5 titles");
    assert_eq!(tr!("details-season-number", number = 3_i64), "Season 3");
}

#[test]
fn detects_ui_language_from_posix_env() {
    assert_eq!(language_from_env(Some("ru_RU.UTF-8"), None), UiLanguage::Ru);
    assert_eq!(language_from_env(Some("uk_UA.UTF-8"), None), UiLanguage::Uk);
    assert_eq!(
        language_from_env(Some("en_US.UTF-8"), Some("uk:ru")),
        UiLanguage::Uk
    );
    assert_eq!(
        language_from_env(Some("C.UTF-8"), Some("ru")),
        UiLanguage::En
    );
    assert_eq!(language_from_env(None, None), UiLanguage::En);
}

#[test]
fn settings_row_subtitles_omit_trailing_periods_and_empty_states_keep_them() {
    for id in [
        "account-sign-in-row-hint",
        "settings-ask-quality-hint",
        "settings-auto-next-hint",
        "settings-sort-voices-hint",
        "settings-player-builtin-hint",
        "settings-player-ask-hint",
        "settings-player-default-hint",
        "settings-player-mpv-hint",
        "settings-clear-cache-hint",
    ] {
        let text = tr!(id);
        assert!(
            !text.ends_with('.'),
            "row subtitle {id} must not end with a period: {text:?}"
        );
    }
    for id in [
        "search-empty-hint",
        "search-prompt-hint",
        "account-not-signed-in-hint",
    ] {
        let text = tr!(id);
        assert!(
            text.ends_with('.'),
            "empty-state description {id} must end with a period: {text:?}"
        );
    }
}
