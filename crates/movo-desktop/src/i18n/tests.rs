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
