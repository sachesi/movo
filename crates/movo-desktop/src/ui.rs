pub mod cards;
pub mod navigation;
pub mod states;

use crate::i18n::{country_name, tr};
use crate::message::Area;
use movo_core::client::countries::{self, CountryEntry};
use movo_core::client::models::{CatalogCategory, MediaType};

pub const PAGE_MARGIN: f32 = 24.0;
pub const CONTENT_MAX_WIDTH: f32 = 960.0;

pub fn area_title(area: Area) -> String {
    match area {
        Area::Home => tr!("nav-home"),
        Area::Catalog => tr!("nav-catalog"),
        Area::Collections => tr!("nav-collections"),
        Area::Search => tr!("nav-search"),
        Area::Favorites => tr!("nav-favorites"),
        Area::History => tr!("nav-history"),
        Area::Notifications => tr!("nav-notifications"),
    }
}

pub fn area_icon(area: Area) -> &'static str {
    match area {
        Area::Home => "user-home-symbolic",
        Area::Catalog => "folder-videos-symbolic",
        Area::Collections => "view-grid-symbolic",
        Area::Search => "system-search-symbolic",
        Area::Favorites => "starred-symbolic",
        Area::History => "document-open-recent-symbolic",
        Area::Notifications => "preferences-system-notifications-symbolic",
    }
}

pub fn media_type_label(media_type: MediaType) -> String {
    match media_type {
        MediaType::Movie => tr!("type-film"),
        MediaType::TVSeries => tr!("type-series"),
        MediaType::Cartoon => tr!("type-cartoon"),
        MediaType::Anime => tr!("type-anime"),
        MediaType::Other => tr!("type-video"),
    }
}

pub fn localized_category_tag(raw: &str) -> Option<String> {
    match raw.trim().to_lowercase().as_str() {
        "фильм" | "фильмы" | "film" | "movie" | "movies" => Some(tr!("type-film")),
        "сериал" | "сериалы" | "series" | "tv series" => Some(tr!("type-series")),
        "мультфильм" | "мультфильмы" | "cartoon" | "cartoons" => {
            Some(tr!("type-cartoon"))
        }
        "аниме" | "anime" => Some(tr!("type-anime")),
        _ => None,
    }
}

pub fn catalog_category_label(category: CatalogCategory) -> String {
    match category {
        CatalogCategory::All => tr!("catalog-all"),
        CatalogCategory::Films => tr!("catalog-movies"),
        CatalogCategory::Series => tr!("catalog-series"),
        CatalogCategory::Cartoons => tr!("catalog-cartoons"),
        CatalogCategory::Animation => tr!("catalog-anime"),
    }
}

pub fn catalog_sort_label(sort: &str) -> String {
    match sort {
        "watching" => tr!("catalog-sort-watching"),
        "new" => tr!("catalog-sort-new"),
        "last" => tr!("catalog-sort-last"),
        _ => tr!("catalog-sort-popular"),
    }
}

pub fn home_section_title(id: &str) -> String {
    match id {
        "hot" => tr!("home-hot"),
        "new" => tr!("home-new"),
        "watching" => tr!("home-watching"),
        "popular" => tr!("home-popular"),
        "awaiting" => tr!("home-coming-soon"),
        _ => tr!("nav-catalog"),
    }
}

pub fn home_section_path(id: &str) -> Option<&'static str> {
    match id {
        "new" => Some("new/"),
        "watching" => Some("new/?filter=watching"),
        "popular" => Some("new/?filter=popular"),
        "awaiting" => Some("announce/"),
        _ => None,
    }
}

pub fn country_label_for_code(code: &str) -> String {
    countries::entries()
        .into_iter()
        .find(|entry| entry.code == code)
        .map(|entry| country_name(&entry).to_owned())
        .unwrap_or_else(|| code.to_owned())
}

pub fn filtered_countries(query: &str) -> Vec<CountryEntry> {
    let needle = query.trim().to_lowercase();
    let mut all = countries::entries();
    if !needle.is_empty() {
        all.retain(|entry| {
            entry.code == needle
                || country_name(entry).to_lowercase().contains(&needle)
                || entry.aliases.iter().any(|alias| alias.contains(&needle))
        });
    }
    all.sort_by(|left, right| country_name(left).cmp(country_name(right)));
    all
}

pub fn hidden_countries_summary(codes: &[String]) -> String {
    if codes.is_empty() {
        return tr!("settings-hidden-none");
    }
    if codes.len() <= 3 {
        return codes
            .iter()
            .map(|code| country_label_for_code(code))
            .collect::<Vec<_>>()
            .join(", ");
    }
    tr!("settings-hidden-count", count = codes.len())
}
