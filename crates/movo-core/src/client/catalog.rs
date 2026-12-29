use super::models::{CatalogCategory, MediaItem};
use super::session::RezkaSession;
use crate::error::ClientError;
use scraper::{ElementRef, Html};

pub(super) fn class_tokens(el: ElementRef<'_>) -> impl Iterator<Item = &str> {
    el.value()
        .attr("class")
        .into_iter()
        .flat_map(str::split_ascii_whitespace)
}

pub(super) fn has_class(el: ElementRef<'_>, name: &str) -> bool {
    class_tokens(el).any(|class| class == name)
}

pub(super) fn trimmed_text(el: ElementRef<'_>) -> String {
    let mut iter = el.text();
    let Some(first) = iter.next() else {
        return String::new();
    };
    let Some(second) = iter.next() else {
        return first.trim().to_owned();
    };
    let mut buf = String::with_capacity(first.len() + second.len());
    buf.push_str(first);
    buf.push_str(second);
    for chunk in iter {
        buf.push_str(chunk);
    }
    let trimmed_end = buf.trim_end().len();
    buf.truncate(trimmed_end);
    let trimmed_start = buf.len() - buf.trim_start().len();
    if trimmed_start > 0 {
        buf.drain(..trimmed_start);
    }
    buf
}

pub(super) fn image_src(el: &ElementRef<'_>) -> Option<String> {
    ["data-src", "data-original", "src"]
        .into_iter()
        .find_map(|attr| {
            el.value()
                .attr(attr)
                .map(str::trim)
                .filter(|value| !value.is_empty())
        })
        .map(str::to_string)
}

pub(super) fn resolve_item_posters(session: &RezkaSession, items: &mut [MediaItem]) {
    for item in items {
        item.poster_url = item
            .poster_url
            .take()
            .map(|value| session.resolve_media_url(&value));
    }
}

pub async fn fetch_catalog(
    session: &RezkaSession,
    category: CatalogCategory,
    filter: Option<&str>, // "popular", "watching", "new", "last"
    page: usize,
) -> Result<Vec<MediaItem>, ClientError> {
    fetch_catalog_for_country(session, None, category, filter, page).await
}

pub async fn fetch_catalog_for_country(
    session: &RezkaSession,
    country: Option<&str>,
    category: CatalogCategory,
    filter: Option<&str>,
    page: usize,
) -> Result<Vec<MediaItem>, ClientError> {
    let mut url_path = match country.and_then(super::countries::provider_path) {
        Some(country_path) => country_path,
        None => category.path().to_string(),
    };

    if page > 1 {
        url_path.push_str(&format!("page/{page}/"));
    }

    let mut query_params = Vec::new();
    if let Some(f) = filter {
        let f_clean = f.trim_matches('/');
        if !f_clean.is_empty() {
            query_params.push(format!("filter={f_clean}"));
        }
    }
    if country.and_then(super::countries::provider_path).is_some() {
        if let Some(genre_id) = category.genre_id() {
            query_params.push(format!("genre={genre_id}"));
        }
    }

    if !query_params.is_empty() {
        url_path.push('?');
        url_path.push_str(&query_params.join("&"));
    }

    let html_content = session.get_html(&url_path).await?;
    let mut items = parse_catalog_html(&html_content);
    resolve_item_posters(session, &mut items);
    Ok(items)
}

pub fn parse_catalog_html(html: &str) -> Vec<MediaItem> {
    let document = Html::parse_document(html);
    parse_catalog_document(&document)
}

pub(super) fn parse_catalog_document(document: &Html) -> Vec<MediaItem> {
    parse_catalog_in(document.root_element())
}

pub(super) fn parse_catalog_in(root: ElementRef<'_>) -> Vec<MediaItem> {
    let mut results = Vec::new();
    let mut stack = vec![root];
    while let Some(el) = stack.pop() {
        if has_class(el, "b-content__inline_item") {
            if let Some(item) = parse_catalog_item(el) {
                results.push(item);
            }
            continue;
        }
        let children: Vec<_> = el.children().filter_map(ElementRef::wrap).collect();
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    results
}

pub(super) fn parse_catalog_item(element: ElementRef<'_>) -> Option<MediaItem> {
    let mut link_el: Option<ElementRef<'_>> = None;
    let mut info_el: Option<ElementRef<'_>> = None;
    let mut poster_url: Option<String> = None;
    let mut rating: Option<f32> = None;
    let mut category: Option<String> = None;

    for el in element.descendants().skip(1).filter_map(ElementRef::wrap) {
        let Some(class_attr) = el.value().attr("class") else {
            continue;
        };
        for class in class_attr.split_ascii_whitespace() {
            match class {
                "b-content__inline_item-link" => {
                    parse_inline_item_link(el, &mut link_el, &mut info_el);
                }
                "b-content__inline_item-cover" if poster_url.is_none() => {
                    poster_url = parse_inline_item_cover(el);
                }
                "rating" if rating.is_none() => {
                    rating = trimmed_text(el).parse::<f32>().ok();
                }
                "cat" if category.is_none() => {
                    category = class_attr
                        .split_ascii_whitespace()
                        .find(|token| *token != "cat")
                        .map(str::to_string);
                }
                _ => {}
            }
        }
    }

    let link = link_el?;
    let url = link.value().attr("href").unwrap_or_default().to_string();
    let title = trimmed_text(link);
    let id = extract_id_from_url(&url);
    let info = info_el.map(trimmed_text);
    let year = info.as_deref().and_then(extract_year);

    Some(MediaItem {
        id,
        title,
        orig_title: None,
        url,
        poster_url,
        year,
        category,
        rating,
        info,
    })
}

fn parse_inline_item_link<'a>(
    el: ElementRef<'a>,
    link_el: &mut Option<ElementRef<'a>>,
    info_el: &mut Option<ElementRef<'a>>,
) {
    for sub_el in el.descendants().skip(1).filter_map(ElementRef::wrap) {
        match sub_el.value().name() {
            "a" if link_el.is_none() => *link_el = Some(sub_el),
            "div" if info_el.is_none() => *info_el = Some(sub_el),
            _ => {}
        }
        if link_el.is_some() && info_el.is_some() {
            break;
        }
    }
}

fn parse_inline_item_cover(el: ElementRef<'_>) -> Option<String> {
    let img = el
        .descendants()
        .skip(1)
        .filter_map(ElementRef::wrap)
        .find(|sub| sub.value().name() == "img")?;
    image_src(&img).map(|url| super::session::normalize_media_url(&url))
}

fn extract_id_from_url(url: &str) -> i64 {
    let clean = url.trim_end_matches('/').trim_end_matches(".html");
    if let Some(pos) = clean.rfind('/') {
        let slug = &clean[pos + 1..];
        if let Some(dash) = slug.find('-') {
            if let Ok(id) = slug[..dash].parse::<i64>() {
                return id;
            }
        }
    }
    0
}

fn extract_year(info: &str) -> Option<i32> {
    let first = info.split(',').next()?;
    let mut digits = [0u8; 4];
    let mut count = 0usize;
    for byte in first.bytes() {
        if byte.is_ascii_digit() {
            if count == 4 {
                return None;
            }
            digits[count] = byte;
            count += 1;
        }
    }
    if count == 4 {
        std::str::from_utf8(&digits).ok()?.parse::<i32>().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
