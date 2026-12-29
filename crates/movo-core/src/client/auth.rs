use super::catalog;
use super::models::{
    FavoritesCollection, MediaItem, NotificationGroup, NotificationItem, ServerHistoryEntry,
    UserProfile,
};
use super::session::RezkaSession;
use crate::error::{ClientError, ErrorKind};
use scraper::{Html, Selector};
use serde_json::Value;
use std::sync::LazyLock;

static USER_NAME_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-users__panel .user_name, .b-topbar__profile .name, .user-name")
        .expect("static selector")
});
static VIP_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(
        ".b-users__panel .vip, .vip-badge, .b-topbar__profile .vip, .b-users__panel_vip",
    )
    .expect("static selector")
});
static PROFILE_MARKER_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse("#email, .b-userprofile__avatar_holder").expect("static selector")
});
static HEAD_TITLE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("head title").expect("static selector"));
static EMAIL_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("#email").expect("static selector"));
static AVATAR_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-userprofile__avatar_holder img").expect("static selector")
});
static NOTIF_BLOCK_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-seriesupdate__block").expect("static selector"));
static NOTIF_DATE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-seriesupdate__block_date").expect("static selector"));
static NOTIF_TRACKED_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".tracked").expect("static selector"));
static NOTIF_LINK_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-seriesupdate__block_list_link").expect("static selector"));
static NOTIF_SEASON_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".season").expect("static selector"));
static NOTIF_CELL_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".cell-2").expect("static selector"));
static PREM_USER_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-tophead-premuser").expect("static selector"));
static FAV_CAT_ITEM_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-favorites_content__cats_list_item[data-cat_id]").expect("static selector")
});
static FAV_NAME_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".name").expect("static selector"));
static FAV_COUNT_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".num-holder, .num").expect("static selector"));
static HISTORY_PAGE_SEL: LazyLock<Selector> = LazyLock::new(|| {
    Selector::parse(".b-videosaves, .b-videosaves__list, .b-videosaves__list_item")
        .expect("static selector")
});
static HISTORY_ITEM_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-videosaves__list_item").expect("static selector"));
static HISTORY_LINK_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".title a").expect("static selector"));
static HISTORY_DELETE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".delete[data-id]").expect("static selector"));
static HISTORY_DATE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".date").expect("static selector"));
static HISTORY_INFO_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".info").expect("static selector"));
static HISTORY_ADD_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".new-episode").expect("static selector"));

pub async fn login_ephemeral(
    session: &RezkaSession,
    email_or_login: &str,
    password: &str,
) -> Result<UserProfile, ClientError> {
    let form_data = [
        ("login_name", email_or_login),
        ("login_password", password),
        ("login_not_save", "0"),
    ];

    let json_resp = session.post_ajax("ajax/login/", &form_data).await?;
    let parsed: Value = serde_json::from_str(&json_resp).map_err(|e| {
        ClientError::new(
            ErrorKind::Malformed,
            format!("Failed to parse login response JSON: {}", e),
        )
    })?;

    let success = parsed
        .get("success")
        .and_then(|s| s.as_bool())
        .unwrap_or(false);
    if !success {
        let msg = parsed
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("Неверный логин или пароль");
        return Err(ClientError::new(ErrorKind::Other, sanitize_message(msg)));
    }

    let user_id = session.authenticated_user_id().ok_or_else(|| {
        session.invalidate_auth();
        ClientError::new(
            ErrorKind::Session,
            "Login response did not establish the required account cookies",
        )
    })?;
    let profile = match fetch_verified_profile(session, &user_id).await {
        Ok(Some(profile)) => profile,
        Ok(None) => {
            session.invalidate_auth();
            return Err(ClientError::new(
                ErrorKind::Session,
                "Authenticated profile verification failed",
            ));
        }
        Err(error) => {
            session.invalidate_auth();
            return Err(error);
        }
    };
    Ok(profile)
}

pub async fn login(
    session: &RezkaSession,
    email_or_login: &str,
    password: &str,
) -> Result<UserProfile, ClientError> {
    let mut profile = login_ephemeral(session, email_or_login, password).await?;
    // On the blocking pool rather than here. The keyring's Secret Service
    // backend reaches D-Bus through zbus, and with `tokio` among zbus's
    // resolved features its blocking API drives that call on a tokio runtime
    // it builds itself. Building one on a runtime worker thread panics, which
    // took the whole sign-in down with it.
    let keyring_session = session.clone();
    let stored_id = profile.user_id.clone();
    profile.is_session_persistent = super::blocking("Storing the session", move || {
        keyring_session.persist_session(&stored_id).is_ok()
    })
    .await
    .unwrap_or(false);
    Ok(profile)
}

pub fn extract_logged_in_username(html: &str) -> Option<String> {
    let doc = Html::parse_document(html);
    doc.select(&USER_NAME_SEL)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
}

pub fn extract_vip_status(html: &str) -> bool {
    let doc = Html::parse_document(html);
    extract_vip_status_in(&doc, html)
}

fn extract_vip_status_in(doc: &Html, html: &str) -> bool {
    if doc.select(&VIP_SEL).next().is_some() {
        return true;
    }
    html.contains("pjs-prem-quality") || html.contains("user-vip") || html.contains("Премиум")
}

pub async fn check_profile(session: &RezkaSession) -> Result<Option<UserProfile>, ClientError> {
    let Some(user_id) = session.authenticated_user_id() else {
        return Ok(None);
    };
    fetch_verified_profile(session, &user_id).await
}

async fn fetch_verified_profile(
    session: &RezkaSession,
    user_id: &str,
) -> Result<Option<UserProfile>, ClientError> {
    let profile_html = session.get_html(&format!("user/{user_id}/")).await?;
    let Some(mut profile) = parse_verified_profile_opt(&profile_html, user_id)? else {
        return Ok(None);
    };
    profile.avatar_url = profile
        .avatar_url
        .map(|value| session.resolve_media_url(&value));
    Ok(Some(profile))
}

fn parse_verified_profile_opt(
    html: &str,
    user_id: &str,
) -> Result<Option<UserProfile>, ClientError> {
    let doc = Html::parse_document(html);
    if doc.select(&PROFILE_MARKER_SEL).next().is_none() {
        return Ok(None);
    }
    let username = doc
        .select(&HEAD_TITLE_SEL)
        .next()
        .map(|node| node.text().collect::<String>().trim().to_string())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            ClientError::new(
                ErrorKind::Malformed,
                "Authenticated profile has no account name",
            )
        })?;
    let email = doc
        .select(&EMAIL_SEL)
        .next()
        .and_then(|node| node.value().attr("value"))
        .map(str::to_string)
        .filter(|value| !value.is_empty());
    let avatar_url = doc
        .select(&AVATAR_SEL)
        .next()
        .and_then(|node| super::catalog::image_src(&node));
    Ok(Some(UserProfile {
        user_id: user_id.to_string(),
        username,
        is_logged_in: true,
        is_vip: extract_vip_status_in(&doc, html),
        email,
        avatar_url,
        premium_days: None,
        is_session_persistent: true,
    }))
}

#[cfg(test)]
fn parse_verified_profile(html: &str, user_id: &str) -> Result<UserProfile, ClientError> {
    parse_verified_profile_opt(html, user_id)?.ok_or_else(|| {
        ClientError::new(
            ErrorKind::Session,
            "Authenticated profile verification failed",
        )
    })
}

pub async fn fetch_notifications(
    session: &RezkaSession,
) -> Result<(Vec<NotificationGroup>, Option<u32>), ClientError> {
    let html = session.get_html("").await?;
    require_authenticated_html(session, &html)?;
    Ok(parse_notifications(&html))
}

fn parse_notifications(html: &str) -> (Vec<NotificationGroup>, Option<u32>) {
    let document = Html::parse_document(html);
    let info_selectors = [&*NOTIF_SEASON_SEL, &*NOTIF_CELL_SEL];
    let groups = document
        .select(&NOTIF_BLOCK_SEL)
        .map(|group| NotificationGroup {
            date: group
                .select(&NOTIF_DATE_SEL)
                .next()
                .map(|node| {
                    node.text()
                        .collect::<String>()
                        .replace("развернуть", "")
                        .trim()
                        .to_string()
                })
                .unwrap_or_default(),
            items: group
                .select(&NOTIF_TRACKED_SEL)
                .filter_map(|item| {
                    let link = item.select(&NOTIF_LINK_SEL).next()?;
                    Some(NotificationItem {
                        title: link.text().collect::<String>().trim().to_string(),
                        url: link.value().attr("href")?.to_string(),
                        info: info_selectors
                            .iter()
                            .filter_map(|selector| item.select(selector).next())
                            .map(|node| node.text().collect::<String>().trim().to_string())
                            .filter(|value| !value.is_empty())
                            .collect::<Vec<_>>()
                            .join(" - "),
                    })
                })
                .collect(),
        })
        .filter(|group| !group.items.is_empty())
        .collect();
    let premium_days = document
        .select(&PREM_USER_SEL)
        .next()
        .map(|node| node.text().collect::<String>())
        .map(|value| {
            value
                .chars()
                .filter(|ch| ch.is_ascii_digit())
                .collect::<String>()
        })
        .and_then(|value| value.parse().ok());
    (groups, premium_days)
}

pub fn logout(session: &RezkaSession, user_id: Option<&str>) -> Result<(), ClientError> {
    session.clear_session(user_id)
}

pub async fn fetch_favorites_categories(
    session: &RezkaSession,
) -> Result<Vec<FavoritesCollection>, ClientError> {
    let html_content = session.get_html("favorites/").await?;
    require_authenticated_html(session, &html_content)?;
    Ok(parse_favorites_categories(&html_content))
}

pub fn parse_favorites_categories(html_content: &str) -> Vec<FavoritesCollection> {
    let doc = Html::parse_document(html_content);
    let mut cats = Vec::new();

    for item in doc.select(&FAV_CAT_ITEM_SEL) {
        let Some(id) = item
            .value()
            .attr("data-cat_id")
            .and_then(|id| id.parse::<i64>().ok())
        else {
            continue;
        };
        let name = item
            .select(&FAV_NAME_SEL)
            .next()
            .map(|el| el.text().collect::<String>().trim().to_string())
            .unwrap_or_else(|| "Коллекция".to_string());
        let count_str = item
            .select(&FAV_COUNT_SEL)
            .next()
            .map(|el| el.text().collect::<String>().trim().to_string())
            .unwrap_or_default();
        let count = count_str
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<usize>()
            .unwrap_or(0);

        cats.push(FavoritesCollection {
            id: Some(id),
            name,
            url: format!("favorites/{id}/"),
            count,
        });
    }

    cats
}

pub async fn fetch_favorites_page(
    session: &RezkaSession,
    cat_id: Option<i64>,
    page: usize,
) -> Result<Vec<MediaItem>, ClientError> {
    let url_path = match cat_id {
        Some(id) if page > 1 => format!("favorites/{}/page/{}/", id, page),
        Some(id) => format!("favorites/{}/", id),
        None if page > 1 => format!("favorites/page/{}/", page),
        None => "favorites/".to_string(),
    };

    let html_content = session.get_html(&url_path).await?;
    require_authenticated_html(session, &html_content)?;
    let mut items = catalog::parse_catalog_html(&html_content);
    catalog::resolve_item_posters(session, &mut items);
    Ok(items)
}

pub async fn add_to_favorites(
    session: &RezkaSession,
    post_id: i64,
    cat_id: i64,
) -> Result<(), ClientError> {
    let post_id_str = post_id.to_string();
    let cat_id_str = cat_id.to_string();
    let form_data = [
        ("post_id", post_id_str.as_str()),
        ("cat_id", cat_id_str.as_str()),
        ("action", "add_post"),
    ];

    let json_resp = session
        .post_ajax_once("ajax/favorites/", &form_data)
        .await?;
    require_json_success(&json_resp, "Failed to update favorites")
}

pub async fn fetch_history(session: &RezkaSession) -> Result<Vec<ServerHistoryEntry>, ClientError> {
    let html = session.get_html("continue/").await?;
    require_authenticated_html(session, &html)?;
    let doc = Html::parse_document(&html);
    if doc.select(&HISTORY_PAGE_SEL).next().is_none() {
        return Err(ClientError::new(
            ErrorKind::Malformed,
            "The provider returned an invalid history page",
        ));
    }
    let mut entries = parse_history_document(&doc);
    for entry in &mut entries {
        entry.poster_url = entry
            .poster_url
            .take()
            .map(|value| session.resolve_media_url(&value));
    }
    Ok(entries)
}

pub fn parse_history(html: &str) -> Vec<ServerHistoryEntry> {
    parse_history_document(&Html::parse_document(html))
}

fn parse_history_document(doc: &Html) -> Vec<ServerHistoryEntry> {
    doc.select(&HISTORY_ITEM_SEL)
        .skip(1)
        .filter_map(|item| {
            let link = item.select(&HISTORY_LINK_SEL).next()?;
            let id = item
                .select(&HISTORY_DELETE_SEL)
                .next()?
                .value()
                .attr("data-id")?
                .to_string();
            Some(ServerHistoryEntry {
                id,
                title: link.text().collect::<String>().trim().to_string(),
                url: link.value().attr("href")?.to_string(),
                poster_url: link.value().attr("data-cover_url").map(str::to_string),
                info: item
                    .select(&HISTORY_INFO_SEL)
                    .next()
                    .map(|node| node.text().collect::<String>().trim().to_string())
                    .filter(|text| !text.is_empty()),
                additional_info: item
                    .select(&HISTORY_ADD_SEL)
                    .next()
                    .map(|node| node.text().collect::<String>().trim().to_string())
                    .filter(|text| !text.is_empty()),
                date: item
                    .select(&HISTORY_DATE_SEL)
                    .next()
                    .map(|node| node.text().collect::<String>().trim().to_string())
                    .filter(|text| !text.is_empty()),
                is_watched: item
                    .value()
                    .attr("class")
                    .is_some_and(|classes| classes.split_whitespace().any(|c| c == "watched-row")),
            })
        })
        .collect()
}

pub async fn save_watch(
    session: &RezkaSession,
    post_id: i64,
    translator_id: i64,
    season: Option<i64>,
    episode: Option<i64>,
) -> Result<(), ClientError> {
    let post_id = post_id.to_string();
    let translator_id = translator_id.to_string();
    let season = season.unwrap_or(0).to_string();
    let episode = episode.unwrap_or(0).to_string();
    // Posted with the app headers like every other write: the provider's edge
    // rejects a browser-shaped post from outside a browser with an empty 403.
    // The site's player sends the save a second into playback, when the
    // position is already real, so the position is reported as one second.
    // `success` is true only when a row was inserted; updating the row of a
    // title already in the history answers false, so the reply is never
    // inspected and the read-back decides.
    let response = session
        .post_ajax(
            "ajax/send_save/",
            &[
                ("post_id", &post_id),
                ("translator_id", &translator_id),
                ("season", &season),
                ("episode", &episode),
                ("current_time", "1"),
            ],
        )
        .await?;
    serde_json::from_str::<Value>(&response)
        .map(|_| ())
        .map_err(|_| {
            ClientError::new(
                ErrorKind::Malformed,
                "Account operation returned malformed JSON",
            )
        })
}

pub async fn remove_history(session: &RezkaSession, id: &str) -> Result<(), ClientError> {
    let response = session
        .post_ajax_once("engine/ajax/cdn_saves_remove.php", &[("id", id)])
        .await?;
    require_json_success(&response, "Failed to remove history item")
}

pub async fn toggle_history_watched(session: &RezkaSession, id: &str) -> Result<(), ClientError> {
    let response = session
        .post_ajax_once("engine/ajax/cdn_saves_view.php", &[("id", id)])
        .await?;
    require_json_success(&response, "Failed to update watched state")
}

pub async fn toggle_schedule_watched(session: &RezkaSession, id: &str) -> Result<(), ClientError> {
    let response = session
        .post_ajax_once("engine/ajax/schedule_watched.php", &[("id", id)])
        .await?;
    require_json_success(&response, "Failed to update episode watched state")
}

fn require_json_success(response: &str, fallback: &str) -> Result<(), ClientError> {
    let parsed: Value = serde_json::from_str(response).map_err(|_| {
        ClientError::new(
            ErrorKind::Malformed,
            "Account operation returned malformed JSON",
        )
    })?;
    if parsed.get("success").and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    let message = parsed
        .get("message")
        .and_then(Value::as_str)
        .map(sanitize_message)
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| fallback.to_string());
    Err(ClientError::new(ErrorKind::Other, message))
}

fn sanitize_message(message: &str) -> String {
    Html::parse_fragment(message)
        .root_element()
        .text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(160)
        .collect()
}

fn require_authenticated_html(session: &RezkaSession, html: &str) -> Result<(), ClientError> {
    if html.contains("login_password") || html.contains("login_name") {
        session.invalidate_auth();
        Err(ClientError::new(
            ErrorKind::Session,
            "Authenticated session was rejected by the official provider",
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
