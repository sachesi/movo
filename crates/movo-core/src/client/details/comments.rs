use super::super::catalog::trimmed_text;
use super::super::models::{Comment, CommentsPage};
use super::super::session::RezkaSession;
use crate::error::{ClientError, ErrorKind};
use scraper::{Html, Selector};
use serde_json::Value;
use std::sync::LazyLock;

static ITEM_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".comments-tree-item").expect("static selector"));
static NAME_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".name").expect("static selector"));
static AVATAR_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".ava img").expect("static selector"));
static DATE_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".date").expect("static selector"));
static TEXT_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".text div").expect("static selector"));
static SPOILER_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".text_spoiler").expect("static selector"));
static LIKE_COUNT_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-comment__like_it").expect("static selector"));
static LIKED_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".show-likes-comment").expect("static selector"));
static NAV_LINK_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-navigation a").expect("static selector"));

pub async fn fetch_comments(
    session: &RezkaSession,
    post_id: i64,
    page: usize,
) -> Result<CommentsPage, ClientError> {
    let response = session
        .get_html(&format!(
            "ajax/get_comments?news_id={post_id}&cstart={page}&type=0&comment_id=0&skin=hdrezka"
        ))
        .await?;
    let value: Value = serde_json::from_str(&response)
        .map_err(|_| ClientError::new(ErrorKind::Provider, "Comments response was malformed"))?;
    let mut page = parse_comments(
        value
            .get("comments")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        value
            .get("navigation")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        page,
    );
    for comment in &mut page.items {
        comment.avatar_url = comment
            .avatar_url
            .take()
            .map(|value| session.resolve_media_url(&value));
    }
    Ok(page)
}

fn parse_comments(html: &str, navigation: &str, page: usize) -> CommentsPage {
    let document = Html::parse_fragment(html);
    let items = document
        .select(&ITEM_SEL)
        .map(|node| {
            let find = |selector: &Selector| node.select(selector).next();
            Comment {
                id: node.value().attr("data-id").unwrap_or_default().to_string(),
                username: find(&NAME_SEL).map(trimmed_text).unwrap_or_default(),
                avatar_url: find(&AVATAR_SEL)
                    .and_then(|item| item.value().attr("src"))
                    .map(str::to_string),
                date: find(&DATE_SEL)
                    .map(|item| {
                        let raw = trimmed_text(item);
                        if raw.contains("оставлен ") {
                            raw.replace("оставлен ", "").trim().to_owned()
                        } else {
                            raw
                        }
                    })
                    .unwrap_or_default(),
                text: find(&TEXT_SEL)
                    .map(collapsed_comment_text)
                    .unwrap_or_default(),
                has_spoiler: find(&SPOILER_SEL).is_some(),
                indent: node
                    .value()
                    .attr("data-indent")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
                likes: find(&LIKE_COUNT_SEL)
                    .and_then(|item| item.value().attr("data-likes_num"))
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
                is_liked: find(&LIKED_SEL).is_some_and(|item| {
                    item.value()
                        .attr("class")
                        .unwrap_or_default()
                        .contains("disabled")
                }),
            }
        })
        .collect();
    let nav = Html::parse_fragment(navigation);
    let total_pages = nav
        .select(&NAV_LINK_SEL)
        .filter_map(|node| node.text().collect::<String>().trim().parse().ok())
        .max()
        .unwrap_or(1);
    CommentsPage {
        items,
        page,
        total_pages,
    }
}

fn collapsed_comment_text(item: scraper::ElementRef<'_>) -> String {
    let mut out = String::new();
    for word in item.text().flat_map(str::split_whitespace) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

pub async fn like_comment(session: &RezkaSession, id: &str) -> Result<(), ClientError> {
    crate::client::details::require_success(
        &session
            .post_ajax_once("engine/ajax/comments_like.php", &[("id", id)])
            .await?,
        "Failed to like comment",
    )
}

#[cfg(test)]
mod tests;
