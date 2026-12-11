use super::models::{CatalogCategory, MediaItem};
use super::session::RezkaSession;
use scraper::{ElementRef, Html, Selector};
use std::sync::LazyLock;

static ITEM_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-content__inline_item").expect("static selector"));
static LINK_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-content__inline_item-link a").expect("static selector"));
static COVER_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-content__inline_item-cover img").expect("static selector")
});
static MISC_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-content__inline_item-link div").expect("static selector"));
static CAT_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".cat").expect("static selector"));
static RATING_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".rating, .b-content__inline_item-cover .rating").expect("static selector")
});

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
) -> Result<Vec<MediaItem>, String> {
    fetch_catalog_for_country(session, None, category, filter, page).await
}

pub async fn fetch_catalog_for_country(
    session: &RezkaSession,
    country: Option<&str>,
    category: CatalogCategory,
    filter: Option<&str>,
    page: usize,
) -> Result<Vec<MediaItem>, String> {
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
    parse_catalog_elements(document.select(&ITEM_SEL))
}

pub(super) fn parse_catalog_in(root: ElementRef<'_>) -> Vec<MediaItem> {
    parse_catalog_elements(root.select(&ITEM_SEL))
}

fn parse_catalog_elements<'a>(items: impl Iterator<Item = ElementRef<'a>>) -> Vec<MediaItem> {
    let mut results = Vec::new();

    for element in items {
        let (title, url, id) = if let Some(link) = element.select(&LINK_SEL).next() {
            let href = link.value().attr("href").unwrap_or_default().to_string();
            let title = link.text().collect::<String>().trim().to_string();
            let id = extract_id_from_url(&href);
            (title, href, id)
        } else {
            continue;
        };

        let poster_url = element
            .select(&COVER_SEL)
            .next()
            .and_then(|img| {
                img.value()
                    .attr("data-src")
                    .or_else(|| img.value().attr("data-original"))
                    .or_else(|| img.value().attr("src"))
            })
            .map(secure_poster_url);

        let info = element
            .select(&MISC_SEL)
            .next()
            .map(|div| div.text().collect::<String>().trim().to_string());

        let year = info.as_ref().and_then(|info_text| extract_year(info_text));

        let rating = element
            .select(&RATING_SEL)
            .next()
            .and_then(|r| r.text().collect::<String>().trim().parse::<f32>().ok());

        let category = element.select(&CAT_SEL).next().and_then(|cat| {
            cat.value()
                .attr("class")
                .and_then(|c| c.split_whitespace().find(|token| *token != "cat"))
                .map(str::to_string)
        });

        results.push(MediaItem {
            id,
            title,
            orig_title: None,
            url,
            poster_url,
            year,
            category,
            rating,
            info,
        });
    }

    results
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

fn secure_poster_url(url: &str) -> String {
    #[cfg(feature = "test-provider")]
    if url.starts_with("http://127.0.0.1") || url.starts_with("http://10.0.2.2") {
        return url.to_string();
    }
    url.strip_prefix("http://")
        .map(|value| format!("https://{value}"))
        .or_else(|| {
            url.strip_prefix("//")
                .map(|value| format!("https://{value}"))
        })
        .unwrap_or_else(|| url.to_string())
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
mod tests {
    use super::parse_catalog_html;

    #[test]
    fn catalog_uses_secure_lazy_poster_url() {
        let items = parse_catalog_html(
            r#"<div class="b-content__inline_item">
                <div class="b-content__inline_item-cover">
                    <img src="placeholder.gif" data-src="http://statichdrezka.ac/poster.jpg">
                </div>
                <div class="b-content__inline_item-link"><a href="/1-test.html">Test</a></div>
            </div>"#,
        );

        assert_eq!(
            items[0].poster_url.as_deref(),
            Some("https://statichdrezka.ac/poster.jpg")
        );
    }
}
