use meridian_i18n::Catalog;
use movo_core::client::countries::CountryEntry;
use std::sync::OnceLock;

const EN_US: &str = include_str!("../locale/en-US/movo.ftl");
const RU: &str = include_str!("../locale/ru/movo.ftl");
const UK: &str = include_str!("../locale/uk/movo.ftl");

pub static CATALOG: Catalog = Catalog::with_builtins("movo", EN_US, &[("ru", RU), ("uk", UK)]);

macro_rules! tr {
    ($id:expr $(,)?) => {
        meridian_i18n::tr!(@ crate::i18n::CATALOG, $id)
    };
    ($id:expr, $($name:ident = $value:expr),+ $(,)?) => {
        meridian_i18n::tr!(@ crate::i18n::CATALOG, $id, $($name = $value),+)
    };
}

pub(crate) use tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLanguage {
    En,
    Ru,
    Uk,
}

pub fn ui_language() -> UiLanguage {
    static LANG: OnceLock<UiLanguage> = OnceLock::new();
    *LANG.get_or_init(detect_ui_language)
}

fn detect_ui_language() -> UiLanguage {
    let env_val = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let primary = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(env_val);
    let listed = env_val("LANGUAGE");
    language_from_env(primary.as_deref(), listed.as_deref())
}

fn base_code(raw: &str) -> String {
    raw.split(['.', '@', '_', '-'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn language_from_env(locale: Option<&str>, listed: Option<&str>) -> UiLanguage {
    let Some(locale) =
        locale.filter(|value| !matches!(base_code(value).as_str(), "" | "c" | "posix"))
    else {
        return UiLanguage::En;
    };
    for candidate in listed.unwrap_or_default().split(':').chain([locale]) {
        match base_code(candidate).as_str() {
            "ru" => return UiLanguage::Ru,
            "uk" => return UiLanguage::Uk,
            "en" => return UiLanguage::En,
            _ => {}
        }
    }
    UiLanguage::En
}

pub fn country_name(entry: &CountryEntry) -> &'static str {
    match ui_language() {
        UiLanguage::En => entry.name.en,
        UiLanguage::Ru => entry.name.ru,
        UiLanguage::Uk => entry.name.uk,
    }
}

#[cfg(test)]
mod tests {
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
}
