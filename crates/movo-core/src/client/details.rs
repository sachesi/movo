use super::catalog;
use super::models::{
    FranchisePart, LinkedItem, MediaDetails, MediaType, Person, Rating, ScheduleGroup, Translator,
    VoiceRating,
};
use super::session::RezkaSession;
use crate::error::{ClientError, ErrorKind};
use regex::Regex;
use scraper::{Html, Selector};
use serde_json::Value;
use std::sync::LazyLock;

/// The numeric score in a rating line such as "IMDb: 7.8 (12 345)".
static RATING_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9]+(?:[.,][0-9]+)?").expect("static regex"));
/// The vote count in parentheses in the same line.
static RATING_VOTES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(([0-9 \t\u{00a0}]+)\)").expect("static regex"));

static TRAILER_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https://[^\"' \t\r\n<]+"#).expect("static regex"));

static SCRIPT_TRANSLATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"initCDN(?:Movies|Series)Events[ \t\r\n]*\([ \t\r\n]*[0-9]+[ \t\r\n]*,[ \t\r\n]*([0-9]+)"#)
        .expect("static regex")
});

static TITLE_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-post__title h1, .b-post__title").expect("static selector")
});
static ORIG_TITLE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__origtitle").expect("static selector"));
static DESC_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__description_text").expect("static selector"));
static COVER_IMG_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-sidecover img").expect("static selector"));
static COVER_LINK_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-sidecover a").expect("static selector"));
static RATING_NUM_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__rating .num").expect("static selector"));
static META_TYPE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("meta[property=\"og:type\"]").expect("static selector"));
static TABLE_ROW_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__info tr").expect("static selector"));
static TD_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("td").expect("static selector"));
static A_SEL: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a").expect("static selector"));
static A_HREF_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("a[href]").expect("static selector"));
static SPAN_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("span").expect("static selector"));
static GO_STATUS_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__go_status").expect("static selector"));
static TR_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-translator__item, #translators-list li").expect("static selector")
});
static PART_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__partcontent_item").expect("static selector"));
static PART_TITLE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".title").expect("static selector"));
static FAV_CHECKED_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".hd-label-row input[checked]").expect("static selector"));
static TRAILER_BTN_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-post__trailer_button, .b-post__trailer").expect("static selector")
});
static POSTED_RATING_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-rating .current").expect("static selector"));
static PERSON_ITEM_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".person-name-item").expect("static selector"));
static VOICE_STATS_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-rgstats__help[title]").expect("static selector"));
static VOICE_ITEM_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-rgstats__list_item").expect("static selector"));
static VOICE_COUNT_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".count").expect("static selector"));
static POST_ID_HOLDER_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse("#user-favorites-holder[data-post_id]").expect("static selector")
});

mod actor;
mod comments;
mod episodes;
mod schedule;

// The scrapers split out of this module stay part of its surface.
pub use actor::fetch_actor;
pub use comments::{fetch_comments, like_comment};
pub use episodes::fetch_episodes;
use episodes::{request_episodes, Episodes};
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

pub fn parse_details_html(html: &str, url: &str) -> Result<MediaDetails, ClientError> {
    let document = Html::parse_document(html);

    let id = extract_post_id(&document, url).ok_or_else(|| {
        ClientError::new(
            ErrorKind::Provider,
            "The provider page has no valid media ID",
        )
    })?;

    let title = document
        .select(&TITLE_SEL)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_else(|| "Без названия".to_string());

    let orig_title = document
        .select(&ORIG_TITLE_SEL)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string());

    let description = document
        .select(&DESC_SEL)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_default();

    let poster_url = document
        .select(&COVER_IMG_SEL)
        .next()
        .and_then(|el| catalog::image_src(&el));

    let poster_hq_url = document
        .select(&COVER_LINK_SEL)
        .next()
        .and_then(|el| el.value().attr("href").map(|s| s.to_string()));

    let rating_rezka = document
        .select(&RATING_NUM_SEL)
        .next()
        .and_then(|el| el.text().collect::<String>().trim().parse::<f32>().ok());

    let media_type = if let Some(meta) = document.select(&META_TYPE_SEL).next() {
        match meta.value().attr("content") {
            Some("video.tv_series") => MediaType::TVSeries,
            Some("video.movie") => MediaType::Movie,
            _ => {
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
        }
    } else if url.contains("/series/") {
        MediaType::TVSeries
    } else {
        MediaType::Movie
    };

    let mut year = None;
    let mut genres = Vec::new();
    let mut countries = Vec::new();
    let mut directors = Vec::new();
    let mut actors = Vec::new();
    let mut duration = None;
    let mut rating_imdb = None;
    let mut rating_kp = None;
    let mut genre_links = Vec::new();
    let mut country_links = Vec::new();
    let mut directors_details = Vec::new();
    let mut actors_details = Vec::new();
    let mut ratings = Vec::new();
    let mut included_in = Vec::new();
    let mut from_collections = Vec::new();

    for row in document.select(&TABLE_ROW_SEL) {
        let cells: Vec<_> = row.select(&TD_SEL).collect();
        if cells.len() >= 2 {
            let key = cells[0].text().collect::<String>().trim().to_lowercase();
            let val_cell = &cells[1];

            if key.contains("год") || key.contains("дата выхода") {
                for link in val_cell.select(&A_SEL) {
                    let text = link.text().collect::<String>();
                    if let Ok(y) = text.trim().parse::<i32>() {
                        year = Some(y);
                        break;
                    }
                }
            } else if key.contains("страна") {
                (countries, country_links) = linked_names_and_items(val_cell);
            } else if key.contains("жанр") {
                (genres, genre_links) = linked_names_and_items(val_cell);
            } else if key.contains("режиссер") {
                (directors, directors_details) = people_with_names(val_cell);
            } else if key.contains("в ролях") {
                (actors, actors_details) = people_with_names(val_cell);
            } else if key.contains("входит в списки") {
                included_in = linked_items(val_cell);
            } else if key.contains("из серии") {
                from_collections = linked_items(val_cell);
            } else if key.contains("время") {
                duration = Some(val_cell.text().collect::<String>().trim().to_string());
            } else if key.contains("рейтинг") {
                let text = val_cell.text().collect::<String>();
                if let Some((_, part)) = text.split_once("IMDb:") {
                    let score_str: String = part
                        .chars()
                        .skip_while(|c| !c.is_ascii_digit())
                        .take_while(|c| c.is_ascii_digit() || *c == '.')
                        .collect();
                    rating_imdb = score_str.parse::<f32>().ok();
                }
                if let Some((_, part)) = text.split_once("Кинопоиск:") {
                    let score_str: String = part
                        .chars()
                        .skip_while(|c| !c.is_ascii_digit())
                        .take_while(|c| c.is_ascii_digit() || *c == '.')
                        .collect();
                    rating_kp = score_str.parse::<f32>().ok();
                }
                ratings = val_cell
                    .select(&SPAN_SEL)
                    .filter_map(|node| parse_rating(node.text().collect::<String>()))
                    .collect();
            }
        }
    }

    // A title announced but not released yet has no player, so no voice-over:
    // the provider turns down every one the app asks it for.
    let pending_release = document.select(&GO_STATUS_SEL).next().is_some();

    // Parse translators list
    let mut translators = Vec::new();
    for tr in document.select(&TR_SEL) {
        if let Some(tr_id_str) = tr.value().attr("data-translator_id") {
            if let Ok(tr_id) = tr_id_str.parse::<i64>() {
                let name = tr.text().collect::<String>().trim().to_string();
                let is_premium = tr
                    .value()
                    .attr("class")
                    .map(|c| c.contains("b-prem_translator"))
                    .unwrap_or(false);
                translators.push(Translator {
                    id: tr_id,
                    name,
                    is_premium,
                    is_camrip: flag(tr.value().attr("data-camrip")),
                    has_ads: flag(tr.value().attr("data-ad")),
                    is_director_cut: flag(tr.value().attr("data-director")),
                });
            }
        }
    }

    // With no list, the title's one voice-over is the one its player starts
    // with. A page with no player has none to offer.
    if translators.is_empty() {
        if let Some(tr_id) = extract_script_translator_id(html) {
            translators.push(Translator {
                id: tr_id,
                name: "По умолчанию".to_string(),
                is_premium: false,
                is_camrip: false,
                has_ads: false,
                is_director_cut: false,
            });
        }
    }
    if pending_release {
        translators.clear();
    }

    // Parse franchises/parts
    let mut franchises = Vec::new();
    for part in document.select(&PART_SEL) {
        let is_current = part
            .value()
            .attr("class")
            .map(|c| c.contains("current"))
            .unwrap_or(false);
        let part_title = part
            .select(&PART_TITLE_SEL)
            .next()
            .map(|t| t.text().collect::<String>().trim().to_string())
            .unwrap_or_default();
        let part_url = if is_current {
            url.to_string()
        } else {
            part.value()
                .attr("data-url")
                .unwrap_or_default()
                .to_string()
        };

        if !part_title.is_empty() {
            franchises.push(FranchisePart {
                title: part_title,
                url: part_url,
                is_current,
            });
        }
    }

    let favorite_category_ids = document
        .select(&FAV_CHECKED_SEL)
        .filter_map(|input| input.value().attr("value")?.parse().ok())
        .collect();

    Ok(MediaDetails {
        id,
        title,
        orig_title,
        url: url.to_string(),
        poster_url,
        poster_hq_url,
        description,
        year,
        media_type,
        rating_rezka,
        rating_imdb,
        rating_kp,
        genres,
        countries,
        directors,
        actors,
        duration,
        translators,
        seasons: Vec::new(),
        franchises,
        genre_links,
        country_links,
        directors_details,
        actors_details,
        ratings,
        voice_ratings: parse_voice_ratings(&document),
        schedules: schedule::parse_schedules(&document),
        related: catalog::parse_catalog_document(&document),
        included_in,
        from_collections,
        has_trailer: document.select(&TRAILER_BTN_SEL).next().is_some(),
        has_posted_rating: document.select(&POSTED_RATING_SEL).next().is_some(),
        favorite_category_ids,
    })
}

fn flag(value: Option<&str>) -> bool {
    matches!(value, Some(value) if value != "0" && !value.is_empty())
}

fn linked_names_and_items(cell: &scraper::ElementRef<'_>) -> (Vec<String>, Vec<LinkedItem>) {
    let mut names = Vec::new();
    let mut items = Vec::new();
    for link in cell.select(&A_SEL) {
        let name = link.text().collect::<String>().trim().to_string();
        if let Some(href) = link.value().attr("href") {
            if !name.is_empty() {
                items.push(LinkedItem {
                    name: name.clone(),
                    url: href.to_string(),
                });
            }
        }
        names.push(name);
    }
    (names, items)
}

fn people_with_names(cell: &scraper::ElementRef<'_>) -> (Vec<String>, Vec<Person>) {
    let items = people(cell);
    let names = items.iter().map(|person| person.name.clone()).collect();
    (names, items)
}

fn linked_items(cell: &scraper::ElementRef<'_>) -> Vec<LinkedItem> {
    cell.select(&A_HREF_SEL)
        .filter_map(|link| {
            let name = link.text().collect::<String>().trim().to_string();
            (!name.is_empty()).then(|| LinkedItem {
                name,
                url: link.value().attr("href").unwrap_or_default().to_string(),
            })
        })
        .collect()
}

fn people(cell: &scraper::ElementRef<'_>) -> Vec<Person> {
    let people = cell.select(&PERSON_ITEM_SEL).collect::<Vec<_>>();
    let nodes = if people.is_empty() {
        cell.select(&A_HREF_SEL).collect()
    } else {
        people
    };
    nodes
        .into_iter()
        .filter_map(|node| {
            let link = node.select(&A_HREF_SEL).next().unwrap_or(node);
            let name = node.text().collect::<String>().trim().to_string();
            (!name.is_empty()).then(|| Person {
                name,
                url: link.value().attr("href").unwrap_or_default().to_string(),
                photo_url: node.value().attr("data-photo").map(str::to_string),
                role: node.value().attr("data-job").map(str::to_string),
            })
        })
        .collect()
}

fn parse_rating(text: String) -> Option<Rating> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let value = RATING_VALUE
        .find(&text)?
        .as_str()
        .replace(',', ".")
        .parse()
        .ok()?;
    Some(Rating {
        name: text
            .split(':')
            .next()
            .unwrap_or("Rating")
            .trim()
            .to_string(),
        value,
        votes: RATING_VOTES
            .captures(&text)
            .and_then(|capture| capture.get(1))
            .map(|votes| votes.as_str().replace(' ', ""))
            .and_then(|votes| votes.parse().ok()),
        url: None,
    })
}

fn parse_voice_ratings(document: &Html) -> Vec<VoiceRating> {
    let Some(raw) = document
        .select(&VOICE_STATS_SEL)
        .next()
        .and_then(|node| node.value().attr("title"))
    else {
        return Vec::new();
    };
    let fragment = Html::parse_fragment(raw);
    fragment
        .select(&VOICE_ITEM_SEL)
        .filter_map(|item| {
            let title = item
                .select(&PART_TITLE_SEL)
                .next()?
                .text()
                .collect::<String>()
                .trim()
                .to_string();
            let rating = item
                .select(&VOICE_COUNT_SEL)
                .next()?
                .text()
                .collect::<String>()
                .replace('%', "")
                .replace(',', ".")
                .trim()
                .parse()
                .ok()?;
            Some(VoiceRating { title, rating })
        })
        .collect()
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

fn extract_post_id(doc: &Html, url: &str) -> Option<i64> {
    doc.select(&POST_ID_HOLDER_SEL)
        .next()
        .and_then(|element| element.value().attr("data-post_id"))
        .and_then(|id| id.parse().ok())
        .filter(|id| *id > 0)
        .or_else(|| {
            url.trim_end_matches('/')
                .rsplit('/')
                .next()?
                .trim_end_matches(".html")
                .split('-')
                .next()?
                .parse()
                .ok()
                .filter(|id| *id > 0)
        })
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
