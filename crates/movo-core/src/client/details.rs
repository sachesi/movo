use super::catalog::{self, class_tokens, trimmed_text};
use super::models::{
    FranchisePart, LinkedItem, MediaDetails, MediaType, Person, Rating, ScheduleGroup, Translator,
    VoiceRating,
};
use super::session::RezkaSession;
use crate::error::{ClientError, ErrorKind};
use regex::Regex;
use scraper::{ElementRef, Html};
use serde_json::Value;
use std::sync::LazyLock;

static TRAILER_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https://[^\"' \t\r\n<]+"#).expect("static regex"));

static SCRIPT_TRANSLATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"initCDN(?:Movies|Series)Events[ \t\r\n]*\([ \t\r\n]*[0-9]+[ \t\r\n]*,[ \t\r\n]*([0-9]+)"#)
        .expect("static regex")
});

mod actor;
mod comments;
mod episodes;
mod metadata;
mod schedule;

// The scrapers split out of this module stay part of its surface.
pub use actor::fetch_actor;
pub use comments::{fetch_comments, like_comment};
pub use episodes::fetch_episodes;
use episodes::{request_episodes, Episodes};
use metadata::{
    find_first_class, find_first_tag, linked_items, linked_names_and_items, parse_first_score,
    parse_rating, parse_voice_ratings_fragment, people_with_names,
};
pub use schedule::{labelled_position, mark_scheduled, schedule_item_for};

pub async fn fetch_details(session: &RezkaSession, url: &str) -> Result<MediaDetails, ClientError> {
    let html_content = session.get_html(url).await?;
    let mut details = parse_details_html(&html_content, url)?;
    details.poster_url = details
        .poster_url
        .map(|value| session.resolve_media_url(&value));
    details.poster_hq_url = details
        .poster_hq_url
        .map(|value| session.resolve_media_url(&value));
    for person in details
        .directors_details
        .iter_mut()
        .chain(details.actors_details.iter_mut())
    {
        person.photo_url = person
            .photo_url
            .take()
            .map(|value| session.resolve_media_url(&value));
    }
    catalog::resolve_item_posters(session, &mut details.related);

    // If it's a TV series, fetch seasons and episodes for the first translator
    if details.media_type == MediaType::TVSeries && !details.translators.is_empty() {
        let first_tr_id = details.translators[0].id;
        if let Ok(reply) = request_episodes(session, details.id, first_tr_id).await {
            take_first_episodes(&mut details, reply);
        }
    }
    mark_scheduled(&mut details.seasons, &details.schedules);

    Ok(details)
}

/// Takes the provider's answer for a series' first voice-over. When that is
/// the only voice-over and the provider has no episodes under it, the series
/// has nothing to play, so none is offered: the app would otherwise offer Play
/// and meet the same refusal.
fn take_first_episodes(details: &mut MediaDetails, reply: Episodes) {
    match reply {
        Episodes::Listed(seasons) => details.seasons = seasons,
        Episodes::Refused(_) if details.translators.len() == 1 => details.translators.clear(),
        Episodes::Refused(_) => {}
    }
}

/// The schedule table of a title's page, where the provider keeps the
/// watched flag of every episode it lists.
pub async fn fetch_schedules(
    session: &RezkaSession,
    url: &str,
) -> Result<Vec<ScheduleGroup>, ClientError> {
    let html = session.get_html(url).await?;
    Ok(parse_schedules_html(&html))
}

/// Parses only the episode schedule tables from a title's HTML document.
pub fn parse_schedules_html(html: &str) -> Vec<ScheduleGroup> {
    let document = Html::parse_document(html);
    schedule::parse_schedules(&document)
}

#[derive(Default)]
struct ParsedDetails {
    post_id: Option<i64>,
    og_type: Option<String>,
    title: Option<String>,
    orig_title: Option<String>,
    description: Option<String>,
    poster_url: Option<String>,
    poster_hq_url: Option<String>,
    rating_rezka: Option<f32>,
    year: Option<i32>,
    genres: Vec<String>,
    countries: Vec<String>,
    directors: Vec<String>,
    actors: Vec<String>,
    duration: Option<String>,
    rating_imdb: Option<f32>,
    rating_kp: Option<f32>,
    genre_links: Vec<LinkedItem>,
    country_links: Vec<LinkedItem>,
    directors_details: Vec<Person>,
    actors_details: Vec<Person>,
    ratings: Vec<Rating>,
    included_in: Vec<LinkedItem>,
    from_collections: Vec<LinkedItem>,
    pending_release: bool,
    translators: Vec<Translator>,
    franchises: Vec<FranchisePart>,
    favorite_category_ids: Vec<i64>,
    voice_ratings: Vec<VoiceRating>,
    schedules: Vec<ScheduleGroup>,
    related: Vec<super::models::MediaItem>,
    has_trailer: bool,
    has_posted_rating: bool,
}

impl ParsedDetails {
    /// Processes `el` and returns `true` when its entire subtree was handled
    /// so the caller skips descending into its children.
    fn visit_element(&mut self, el: ElementRef<'_>, url: &str) -> bool {
        if self.post_id.is_none() && el.value().id() == Some("user-favorites-holder") {
            self.post_id = el
                .value()
                .attr("data-post_id")
                .and_then(|id| id.parse().ok())
                .filter(|id| *id > 0);
        }
        if self.og_type.is_none()
            && el.value().name() == "meta"
            && el.value().attr("property") == Some("og:type")
        {
            self.og_type = el.value().attr("content").map(str::to_owned);
            return true;
        }

        let mut is_translator_item = false;
        let mut skip_children = false;
        for class in class_tokens(el) {
            if class == "b-translator__item" {
                if is_translator_item {
                    continue;
                }
                is_translator_item = true;
            }
            if self.visit_class(class, el, url) {
                skip_children = true;
            }
        }

        if !is_translator_item
            && el.value().name() == "li"
            && el.value().attr("data-translator_id").is_some()
            && has_ancestor_id(el, "translators-list")
        {
            self.push_translator(el);
            return true;
        }
        skip_children
    }

    fn visit_class(&mut self, class: &str, el: ElementRef<'_>, url: &str) -> bool {
        match class {
            "b-post__title" if self.title.is_none() => {
                let target = find_first_tag(el, "h1").unwrap_or(el);
                self.title = Some(trimmed_text(target));
                true
            }
            "b-post__origtitle" if self.orig_title.is_none() => {
                self.orig_title = Some(trimmed_text(el));
                true
            }
            "b-post__description_text" if self.description.is_none() => {
                self.description = Some(trimmed_text(el));
                true
            }
            // Keep descending into `b-sidecover` and `b-post__info` because
            // status, rating, and voice-stats nodes can be nested inside them.
            "b-sidecover" => {
                self.parse_sidecover(el);
                false
            }
            "b-post__info" => {
                self.parse_info_table(el);
                false
            }
            "b-post__rating" if self.rating_rezka.is_none() => {
                if let Some(num) = find_first_class(el, "num") {
                    self.rating_rezka = trimmed_text(num).parse::<f32>().ok();
                }
                true
            }
            _ => self.visit_extra_class(class, el, url),
        }
    }

    fn visit_extra_class(&mut self, class: &str, el: ElementRef<'_>, url: &str) -> bool {
        match class {
            "b-post__go_status" => {
                self.pending_release = true;
                true
            }
            "b-translator__item" => {
                self.push_translator(el);
                true
            }
            "b-post__partcontent_item" => {
                self.push_franchise_part(el, url);
                true
            }
            "hd-label-row" => {
                self.push_checked_favorites(el);
                true
            }
            "b-rgstats__help" if self.voice_ratings.is_empty() => {
                if let Some(raw) = el.value().attr("title") {
                    self.voice_ratings = parse_voice_ratings_fragment(raw);
                }
                true
            }
            "b-post__schedule_block" => {
                self.schedules.push(schedule::parse_schedule_block(el));
                true
            }
            "b-content__inline_item" => {
                if let Some(item) = catalog::parse_catalog_item(el) {
                    self.related.push(item);
                }
                true
            }
            "b-post__trailer_button" | "b-post__trailer" => {
                self.has_trailer = true;
                true
            }
            "b-rating" if !self.has_posted_rating => {
                self.has_posted_rating = find_first_class(el, "current").is_some();
                true
            }
            _ => false,
        }
    }

    fn parse_sidecover(&mut self, el: ElementRef<'_>) {
        for node in el.descendants().skip(1) {
            let Some(sub) = ElementRef::wrap(node) else {
                continue;
            };
            match sub.value().name() {
                "img" if self.poster_url.is_none() => self.poster_url = catalog::image_src(&sub),
                "a" if self.poster_hq_url.is_none() => {
                    self.poster_hq_url = sub.value().attr("href").map(str::to_string);
                }
                _ => {}
            }
            if self.poster_url.is_some() && self.poster_hq_url.is_some() {
                break;
            }
        }
    }

    fn parse_info_table(&mut self, table: ElementRef<'_>) {
        let mut stack = vec![table];
        while let Some(el) = stack.pop() {
            if el.value().name() == "tr" {
                let mut key_cell = None;
                let mut val_cell = None;
                for child in el.children() {
                    if let Some(td) = ElementRef::wrap(child) {
                        if td.value().name() == "td" {
                            if key_cell.is_none() {
                                key_cell = Some(td);
                            } else {
                                val_cell = Some(td);
                                break;
                            }
                        }
                    }
                }
                if let (Some(key_cell), Some(val_cell)) = (key_cell, val_cell) {
                    let key = trimmed_text(key_cell).to_lowercase();
                    self.parse_info_row(&key, val_cell);
                }
                continue;
            }
            let start = stack.len();
            for child in el.children() {
                if let Some(child_el) = ElementRef::wrap(child) {
                    stack.push(child_el);
                }
            }
            stack[start..].reverse();
        }
    }

    fn parse_info_row(&mut self, key: &str, val_cell: ElementRef<'_>) {
        if key.contains("год") || key.contains("дата выхода") {
            for node in val_cell.descendants().skip(1) {
                if let Some(link) = ElementRef::wrap(node) {
                    if link.value().name() == "a" {
                        if let Ok(y) = trimmed_text(link).parse::<i32>() {
                            self.year = Some(y);
                            break;
                        }
                    }
                }
            }
        } else if key.contains("страна") {
            (self.countries, self.country_links) = linked_names_and_items(val_cell);
        } else if key.contains("жанр") {
            (self.genres, self.genre_links) = linked_names_and_items(val_cell);
        } else if key.contains("режиссер") {
            (self.directors, self.directors_details) = people_with_names(val_cell);
        } else if key.contains("в ролях") {
            (self.actors, self.actors_details) = people_with_names(val_cell);
        } else if key.contains("входит в списки") {
            self.included_in = linked_items(val_cell);
        } else if key.contains("из серии") {
            self.from_collections = linked_items(val_cell);
        } else if key.contains("время") {
            self.duration = Some(trimmed_text(val_cell));
        } else if key.contains("рейтинг") {
            self.parse_ratings_cell(val_cell);
        }
    }

    fn parse_ratings_cell(&mut self, val_cell: ElementRef<'_>) {
        let text: String = val_cell.text().collect();
        if let Some((_, part)) = text.split_once("IMDb:") {
            self.rating_imdb = parse_first_score(part);
        }
        if let Some((_, part)) = text.split_once("Кинопоиск:") {
            self.rating_kp = parse_first_score(part);
        }
        for node in val_cell.descendants().skip(1) {
            if let Some(span) = ElementRef::wrap(node) {
                if span.value().name() == "span" {
                    let raw: String = span.text().collect();
                    if let Some(rating) = parse_rating(&raw) {
                        self.ratings.push(rating);
                    }
                }
            }
        }
    }

    fn push_translator(&mut self, tr: ElementRef<'_>) {
        let Some(tr_id) = tr
            .value()
            .attr("data-translator_id")
            .and_then(|s| s.parse::<i64>().ok())
        else {
            return;
        };
        let translator = Translator {
            id: tr_id,
            name: trimmed_text(tr),
            is_premium: tr
                .value()
                .attr("class")
                .is_some_and(|c| c.contains("b-prem_translator")),
            is_camrip: flag(tr.value().attr("data-camrip")),
            has_ads: flag(tr.value().attr("data-ad")),
            is_director_cut: flag(tr.value().attr("data-director")),
        };
        if !self.translators.contains(&translator) {
            self.translators.push(translator);
        }
    }

    fn push_franchise_part(&mut self, part: ElementRef<'_>, url: &str) {
        let is_current = part
            .value()
            .attr("class")
            .is_some_and(|c| c.contains("current"));
        let part_title = find_first_class(part, "title")
            .map(trimmed_text)
            .unwrap_or_default();
        if part_title.is_empty() {
            return;
        }
        let part_url = if is_current {
            url.to_string()
        } else {
            part.value()
                .attr("data-url")
                .unwrap_or_default()
                .to_string()
        };
        self.franchises.push(FranchisePart {
            title: part_title,
            url: part_url,
            is_current,
        });
    }

    fn push_checked_favorites(&mut self, row: ElementRef<'_>) {
        for node in row.descendants().skip(1) {
            let Some(input) = ElementRef::wrap(node) else {
                continue;
            };
            if input.value().name() == "input" && input.value().attr("checked").is_some() {
                if let Some(id) = input.value().attr("value").and_then(|v| v.parse().ok()) {
                    self.favorite_category_ids.push(id);
                }
            }
        }
    }
}

pub fn parse_details_html(html: &str, url: &str) -> Result<MediaDetails, ClientError> {
    let document = Html::parse_document(html);
    let mut parsed = ParsedDetails::default();
    let mut stack = vec![document.root_element()];
    while let Some(el) = stack.pop() {
        if parsed.visit_element(el, url) {
            continue;
        }
        let start = stack.len();
        for child in el.children() {
            if let Some(child_el) = ElementRef::wrap(child) {
                stack.push(child_el);
            }
        }
        stack[start..].reverse();
    }

    let id = parsed
        .post_id
        .or_else(|| extract_post_id_from_url(url))
        .ok_or_else(|| {
            ClientError::new(
                ErrorKind::Provider,
                "The provider page has no valid media ID",
            )
        })?;

    let media_type = resolve_media_type(parsed.og_type.as_deref(), url);

    // With no list, the title's one voice-over is the one its player starts
    // with. A page with no player has none to offer.
    if parsed.translators.is_empty() {
        if let Some(tr_id) = extract_script_translator_id(html) {
            parsed.translators.push(Translator {
                id: tr_id,
                name: "По умолчанию".to_string(),
                is_premium: false,
                is_camrip: false,
                has_ads: false,
                is_director_cut: false,
            });
        }
    }
    if parsed.pending_release {
        parsed.translators.clear();
    }

    Ok(MediaDetails {
        id,
        title: parsed.title.unwrap_or_else(|| "Без названия".to_string()),
        orig_title: parsed.orig_title,
        url: url.to_string(),
        poster_url: parsed.poster_url,
        poster_hq_url: parsed.poster_hq_url,
        description: parsed.description.unwrap_or_default(),
        year: parsed.year,
        media_type,
        rating_rezka: parsed.rating_rezka,
        rating_imdb: parsed.rating_imdb,
        rating_kp: parsed.rating_kp,
        genres: parsed.genres,
        countries: parsed.countries,
        directors: parsed.directors,
        actors: parsed.actors,
        duration: parsed.duration,
        translators: parsed.translators,
        seasons: Vec::new(),
        franchises: parsed.franchises,
        genre_links: parsed.genre_links,
        country_links: parsed.country_links,
        directors_details: parsed.directors_details,
        actors_details: parsed.actors_details,
        ratings: parsed.ratings,
        voice_ratings: parsed.voice_ratings,
        schedules: parsed.schedules,
        related: parsed.related,
        included_in: parsed.included_in,
        from_collections: parsed.from_collections,
        has_trailer: parsed.has_trailer,
        has_posted_rating: parsed.has_posted_rating,
        favorite_category_ids: parsed.favorite_category_ids,
    })
}

fn resolve_media_type(og_type: Option<&str>, url: &str) -> MediaType {
    match og_type {
        Some("video.tv_series") => MediaType::TVSeries,
        Some("video.movie") => MediaType::Movie,
        Some(_) => {
            if url.contains("/series/") {
                MediaType::TVSeries
            } else if url.contains("/cartoons/") {
                MediaType::Cartoon
            } else if url.contains("/animation/") {
                MediaType::Anime
            } else {
                MediaType::Movie
            }
        }
        None if url.contains("/series/") => MediaType::TVSeries,
        None => MediaType::Movie,
    }
}

fn has_ancestor_id(el: ElementRef<'_>, id: &str) -> bool {
    let mut current = el.parent();
    while let Some(parent) = current {
        if let Some(parent_el) = ElementRef::wrap(parent) {
            if parent_el.value().id() == Some(id) {
                return true;
            }
        }
        current = parent.parent();
    }
    false
}

fn flag(value: Option<&str>) -> bool {
    matches!(value, Some(value) if value != "0" && !value.is_empty())
}

pub async fn fetch_trailer(
    session: &RezkaSession,
    post_id: i64,
) -> Result<Option<String>, ClientError> {
    let id = post_id.to_string();
    let response = session
        .post_ajax("engine/ajax/gettrailervideo.php", &[("id", &id)])
        .await?;
    let value: Value = serde_json::from_str(&response)
        .map_err(|_| ClientError::new(ErrorKind::Provider, "Trailer response was malformed"))?;
    if value.get("success").and_then(Value::as_bool) != Some(true) {
        return Ok(None);
    }
    let code = value
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or_default();
    Ok(TRAILER_URL.find(code).map(|url| url.as_str().to_string()))
}

pub async fn post_rating(
    session: &RezkaSession,
    post_id: i64,
    rating: u8,
) -> Result<(), ClientError> {
    if !(1..=10).contains(&rating) {
        return Err(ClientError::new(
            ErrorKind::Other,
            "Rating must be between 1 and 10",
        ));
    }
    let id = post_id.to_string();
    let rating = rating.to_string();
    require_success(
        &session
            .post_ajax_once(
                "engine/ajax/rating.php",
                &[("news_id", &id), ("go_rate", &rating), ("skin", "hdrezka")],
            )
            .await?,
        "Failed to update rating",
    )
}

fn require_success(response: &str, fallback: &str) -> Result<(), ClientError> {
    let value: Value = serde_json::from_str(response)
        .map_err(|_| ClientError::new(ErrorKind::Provider, "Provider response was malformed"))?;
    if value.get("success").and_then(Value::as_bool) == Some(true) {
        Ok(())
    } else {
        Err(ClientError::new(ErrorKind::Provider, fallback))
    }
}

fn extract_post_id_from_url(url: &str) -> Option<i64> {
    url.trim_end_matches('/')
        .rsplit('/')
        .next()?
        .trim_end_matches(".html")
        .split('-')
        .next()?
        .parse()
        .ok()
        .filter(|id| *id > 0)
}

fn extract_script_translator_id(html: &str) -> Option<i64> {
    SCRIPT_TRANSLATOR
        .captures(html)?
        .get(1)?
        .as_str()
        .parse::<i64>()
        .ok()
}

#[cfg(test)]
mod tests;
