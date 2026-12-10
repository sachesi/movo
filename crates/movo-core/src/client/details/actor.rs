use super::super::models::{ActorDetails, ActorRole};
use super::super::session::RezkaSession;
use scraper::{Html, Selector};
use std::sync::LazyLock;

static NAME_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__title .t1").expect("static selector"));
static ORIG_NAME_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__title .t2").expect("static selector"));
static PHOTO_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-sidecover img").expect("static selector"));
static CAREER_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-person__career").expect("static selector"));
static H2_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("h2").expect("static selector"));
static CAREER_STATS_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-person__career_stats").expect("static selector"));
static INFO_ROW_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse(".b-post__info tr").expect("static selector"));
static TD_SEL: LazyLock<Selector> =
    LazyLock::new(|| Selector::parse("td").expect("static selector"));
static A_SEL: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a").expect("static selector"));

pub async fn fetch_actor(session: &RezkaSession, url: &str) -> Result<ActorDetails, String> {
    let html = session.get_html(url).await?;
    let mut actor = parse_actor_html(&html);
    actor.photo_url = actor
        .photo_url
        .map(|value| session.resolve_media_url(&value));
    crate::client::catalog::resolve_item_posters(session, &mut actor.films);
    for role in &mut actor.roles {
        crate::client::catalog::resolve_item_posters(session, &mut role.films);
    }
    Ok(actor)
}

fn parse_actor_html(html: &str) -> ActorDetails {
    let document = Html::parse_document(html);
    let text = |selector: &Selector| {
        document
            .select(selector)
            .next()
            .map(|node| node.text().collect::<String>().trim().to_string())
            .filter(|value| !value.is_empty())
    };
    let mut actor = ActorDetails {
        name: text(&NAME_SEL).unwrap_or_default(),
        original_name: text(&ORIG_NAME_SEL),
        photo_url: document
            .select(&PHOTO_SEL)
            .next()
            .and_then(|node| node.value().attr("src"))
            .map(str::to_string),
        careers: Vec::new(),
        birth_date: None,
        birth_place: None,
        height: None,
        films: crate::client::catalog::parse_catalog_document(&document),
        roles: document
            .select(&CAREER_SEL)
            .map(|role| ActorRole {
                name: role
                    .select(&H2_SEL)
                    .next()
                    .map(|node| node.text().collect::<String>().trim().to_string())
                    .unwrap_or_default(),
                info: role
                    .select(&CAREER_STATS_SEL)
                    .next()
                    .map(|node| node.text().collect::<String>().trim().to_string())
                    .unwrap_or_default(),
                films: crate::client::catalog::parse_catalog_in(role),
            })
            .collect(),
    };
    for row in document.select(&INFO_ROW_SEL) {
        let parts = row.select(&TD_SEL).collect::<Vec<_>>();
        if parts.len() < 2 {
            continue;
        }
        let key = parts[0].text().collect::<String>().to_lowercase();
        let value = parts[1].text().collect::<String>().trim().to_string();
        if key.contains("дата рождения") {
            actor.birth_date = Some(value);
        } else if key.contains("место рождения") {
            actor.birth_place = Some(value);
        } else if key.contains("рост") {
            actor.height = Some(value);
        } else if key.contains("карьера") {
            actor.careers = parts[1]
                .select(&A_SEL)
                .map(|node| node.text().collect::<String>().trim().to_string())
                .collect();
        }
    }
    actor
}
#[cfg(test)]
mod tests {
    use super::parse_actor_html;

    #[test]
    fn parses_actor_pages() {
        let actor = parse_actor_html(
            r#"<div class="b-post__title"><span class="t1">Name</span><span class="t2">Original</span></div><div class="b-sidecover"><img src="photo.jpg"></div><table class="b-post__info"><tr><td>Дата рождения:</td><td>1 Jan</td></tr><tr><td>Карьера:</td><td><a>Actor</a></td></tr></table>"#,
        );
        assert_eq!(actor.name, "Name");
        assert_eq!(actor.careers, vec!["Actor"]);
    }
}
