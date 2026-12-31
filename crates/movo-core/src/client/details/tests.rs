use super::episodes::{parse_episodes_html, Episodes};
use super::{parse_details_html, take_first_episodes};
use crate::client::models::Translator;

const SERIES_PAGE: &str = r#"
        <h1 class="b-post__title">Upcoming</h1>
        <script>sof.tv.initCDNSeriesEvents(42, 56, 1, 1, false, 'hdrezka');</script>
    "#;

fn voice(id: i64) -> Translator {
    Translator {
        id,
        name: format!("voice {id}"),
        is_premium: false,
        is_camrip: false,
        has_ads: false,
        is_director_cut: false,
    }
}

#[test]
fn a_title_without_a_list_offers_the_voice_over_its_player_starts_with() {
    let details =
        parse_details_html(SERIES_PAGE, "https://example.test/series/42-upcoming.html").unwrap();

    assert_eq!(
        details.translators.iter().map(|t| t.id).collect::<Vec<_>>(),
        vec![56]
    );
}

#[test]
fn a_title_not_released_yet_offers_no_voice_over() {
    let page = format!(r#"{SERIES_PAGE}<div class="b-post__go_status">Ожидается</div>"#);

    let details =
        parse_details_html(&page, "https://example.test/series/42-upcoming.html").unwrap();

    assert!(details.translators.is_empty());
}

#[test]
fn a_page_without_a_player_offers_no_voice_over() {
    let details = parse_details_html(
        r#"<h1 class="b-post__title">No player</h1>"#,
        "https://example.test/films/42-no-player.html",
    )
    .unwrap();

    assert!(details.translators.is_empty());
}

#[test]
fn a_series_whose_only_voice_over_has_no_episodes_offers_none() {
    let mut details =
        parse_details_html(SERIES_PAGE, "https://example.test/series/42-upcoming.html").unwrap();

    take_first_episodes(&mut details, Episodes::Refused("not found".to_string()));

    assert!(details.translators.is_empty());
}

#[test]
fn a_refused_first_voice_over_leaves_the_others_to_choose_from() {
    let mut details =
        parse_details_html(SERIES_PAGE, "https://example.test/series/42-upcoming.html").unwrap();
    details.translators = vec![voice(1), voice(2)];

    take_first_episodes(&mut details, Episodes::Refused("not found".to_string()));

    assert_eq!(details.translators.len(), 2);
}

#[test]
fn parses_account_membership_and_watched_episode_state() {
    let details = parse_details_html(
        r#"
                <h1 class="b-post__title">Test</h1>
                <div class="hd-label-row"><input value="2" checked></div>
                <div class="hd-label-row"><input value="7"></div>
            "#,
        "https://example.test/films/42-test.html",
    )
    .unwrap();
    assert_eq!(details.favorite_category_ids, vec![2]);

    let seasons = parse_episodes_html(
        r#"<li class="b-simple_season__item" data-tab_id="1">Season 1</li>"#,
        r#"<li class="b-simple_episode__item watched" data-season_id="1" data-episode_id="3" data-id="watch-9">Episode 3</li>"#,
    );
    assert_eq!(seasons[0].episodes[0].watch_id.as_deref(), Some("watch-9"));
    assert!(seasons[0].episodes[0].is_watched);
}

#[test]
fn rejects_missing_or_zero_media_id() {
    assert!(parse_details_html(
        r#"<h1 class="b-post__title">Unknown</h1>"#,
        "https://example.test/films/unknown.html",
    )
    .is_err());
    assert!(parse_details_html(
        r#"<div id="user-favorites-holder" data-post_id="0"></div>"#,
        "https://example.test/films/unknown.html",
    )
    .is_err());
}

#[test]
fn parses_detail_page_surfaces() {
    let details = parse_details_html(r#"
            <div id="user-favorites-holder" data-post_id="42"></div>
            <div class="b-post__title"><h1>Show</h1></div>
            <table class="b-post__info">
              <tr><td>Страна:</td><td><a href="/country/us/">США</a></td></tr>
              <tr><td>Жанр:</td><td><a href="/genre/drama/">Драма</a></td></tr>
              <tr><td>Режиссер:</td><td><span class="person-name-item" data-photo="p.jpg" data-job="director"><a href="/person/1/"><span>Director</span></a></span></td></tr>
              <tr><td>В ролях актеры:</td><td><span class="person-name-item"><a href="/person/2/"><span>Actor</span></a></span></td></tr>
              <tr><td>Из серии:</td><td><a href="/collections/x/">Saga</a></td></tr>
            </table>
            <div class="b-post__schedule_block"><div class="b-post__schedule_block_title"><span class="title">Season 1</span></div><table><tr><td>1 серия</td><td><b>Pilot</b><span>Pilot original</span></td><td><i class="watched" data-id="w1"></i></td><td>1 Jan</td><td><span class="exists-episode">✓</span></td></tr></table></div>
            <div class="b-rgstats__help" title="&lt;div class='b-rgstats__list_item'&gt;&lt;span class='title'&gt;Voice&lt;/span&gt;&lt;span class='count'&gt;87,5%&lt;/span&gt;&lt;/div&gt;"></div>
            <button class="b-post__trailer_button"></button><div class="b-rating"><span class="current"></span></div>
        "#, "https://example.test/series/42-show.html").unwrap();
    assert_eq!(details.genre_links[0].url, "/genre/drama/");
    assert_eq!(details.directors_details[0].name, "Director");
    assert_eq!(details.actors_details[0].url, "/person/2/");
    assert_eq!(details.from_collections[0].name, "Saga");
    assert_eq!(details.schedules[0].items[0].id, "w1");
    assert!(details.schedules[0].items[0].is_watched);
    // The release marker reaches the model as text, never as markup.
    assert!(details.schedules[0].items[0].is_released);
    assert_eq!(
        details.schedules[0].items[0].release_status.as_deref(),
        Some("\u{2713}")
    );
    assert_eq!(details.voice_ratings[0].rating, 87.5);
    assert!(details.has_trailer && details.has_posted_rating);
    assert_eq!(details.countries, ["США"]);
    assert_eq!(details.genres, ["Драма"]);
    assert_eq!(details.directors, ["Director"]);
    assert_eq!(details.actors, ["Actor"]);
}

#[test]
fn parses_voice_ratings_and_status_nested_inside_info_table() {
    let details = parse_details_html(
        r#"
            <div id="user-favorites-holder" data-post_id="42"></div>
            <div class="b-post__title"><h1>Show</h1></div>
            <div class="b-sidecover">
              <a href="/poster-hq.jpg"><img src="/poster.jpg"></a>
              <span class="b-post__go_status">Скоро</span>
            </div>
            <table class="b-post__info">
              <tr><td>Рейтинги:</td><td><div class="b-post__rating"><span class="num">8.4</span></div></td></tr>
              <tr><td>В переводе:</td><td>Дубляж <span class="b-rgstats__help" title="&lt;div class='b-rgstats__list_item'&gt;&lt;span class='title'&gt;LostFilm&lt;/span&gt;&lt;span class='count'&gt;64,2%&lt;/span&gt;&lt;/div&gt;"></span></td></tr>
            </table>
            <script>sof.tv.initCDNSeriesEvents(42, 56, 1, 1, false, 'hdrezka');</script>
        "#,
        "https://example.test/series/42-show.html",
    )
    .unwrap();
    assert_eq!(details.rating_rezka, Some(8.4));
    assert_eq!(details.voice_ratings.len(), 1);
    assert_eq!(details.voice_ratings[0].title, "LostFilm");
    assert_eq!(details.voice_ratings[0].rating, 64.2);
    assert!(
        details.translators.is_empty(),
        "b-post__go_status inside b-sidecover must mark pending release"
    );
}

#[test]
fn parse_schedules_html_matches_full_details_without_needing_media_id() {
    let html = r#"
            <div class="b-post__schedule_block">
              <div class="b-post__schedule_block_title"><span class="title">Season 2</span></div>
              <table>
                <tr><td>1 серия</td><td><b>Return</b><span>Back</span></td><td><i class="watched" data-id="s2e1"></i></td><td>5 May</td><td><span class="exists-episode">✓</span></td></tr>
                <tr><td>2 серия</td><td><b>Next</b></td><td><i data-id="s2e2"></i></td><td>12 May</td><td></td></tr>
              </table>
            </div>
        "#;
    let groups = super::parse_schedules_html(html);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].name, "Season 2");
    assert_eq!(groups[0].items.len(), 2);
    assert_eq!(groups[0].items[0].id, "s2e1");
    assert!(groups[0].items[0].is_watched);
    assert!(!groups[0].items[1].is_watched);
}

fn build_large_details_html(
    actor_count: usize,
    translator_count: usize,
    season_count: usize,
    episodes_per_season: usize,
    related_count: usize,
) -> String {
    use std::fmt::Write as _;

    let mut html = String::with_capacity(192 * 1024);
    html.push_str(
        r#"<!DOCTYPE html><html><head><meta property="og:type" content="video.tv_series"></head><body>
        <div id="user-favorites-holder" data-post_id="9001"></div>
        <div class="b-post__title"><h1>Large Series</h1></div>
        <div class="b-post__origtitle">Large Series Original</div>
        <div class="b-post__description_text">Detailed synopsis for large HTML parsing.</div>
        <div class="b-sidecover"><a href="/posters/hq/9001.jpg"><img data-src="/posters/9001.jpg"></a></div>
        <div class="b-post__rating"><span class="num">8.7</span></div>
        <table class="b-post__info">
          <tr><td>Дата выхода:</td><td><a href="/year/2025/">2025</a></td></tr>
          <tr><td>Страна:</td><td><a href="/country/us/">США</a>, <a href="/country/uk/">Великобритания</a></td></tr>
          <tr><td>Жанр:</td><td><a href="/genre/drama/">Драма</a>, <a href="/genre/sci-fi/">Фантастика</a></td></tr>
          <tr><td>Время:</td><td>52 мин.</td></tr>
          <tr><td>Рейтинги:</td><td><span>IMDb: 8.6 (123 456)</span><span>Кинопоиск: 8.4 (45 678)</span></td></tr>
          <tr><td>В ролях актеры:</td><td>"#,
    );
    for idx in 0..actor_count {
        let _ = write!(
            html,
            r#"<span class="person-name-item" data-photo="/p/{idx}.jpg"><a href="/person/{idx}/"><span>Actor {idx}</span></a></span>"#
        );
    }
    html.push_str(r#"</td></tr></table><ul id="translators-list">"#);
    for idx in 1..=translator_count {
        let premium = if idx % 5 == 0 {
            " b-prem_translator"
        } else {
            ""
        };
        let _ = write!(
            html,
            r#"<li class="b-translator__item{premium}" data-translator_id="{idx}" data-camrip="0" data-ad="0" data-director="0">Voice {idx}</li>"#
        );
    }
    html.push_str("</ul>");
    for season in 1..=season_count {
        let _ = write!(
            html,
            r#"<div class="b-post__schedule_block"><div class="b-post__schedule_block_title"><span class="title">Season {season}</span></div><table>"#
        );
        for ep in 1..=episodes_per_season {
            let watched = if ep % 3 == 0 { " watched" } else { "" };
            let _ = write!(
                html,
                r#"<tr><td>{ep} серия</td><td><b>Episode {season}-{ep}</b><span>Ep {season}.{ep}</span></td><td><i class="b-watch{watched}" data-id="s{season}e{ep}"></i></td><td>1 Jan</td><td><span class="exists-episode">✓</span></td></tr>"#
            );
        }
        html.push_str("</table></div>");
    }
    html.push_str(r#"<div class="b-content__inline_items">"#);
    for idx in 1..=related_count {
        let _ = write!(
            html,
            r#"<div class="b-content__inline_item"><div class="b-content__inline_item-cover"><a href="/series/{idx}-related.html"><img data-src="/rel/{idx}.jpg"><span class="cat series">Series</span><span class="rating">7.9</span></a></div><div class="b-content__inline_item-link"><a href="/series/{idx}-related.html">Related {idx}</a><div>2024, США, Драма</div></div></div>"#
        );
    }
    html.push_str("</div></body></html>");
    html
}

#[test]
fn parse_details_deduplicates_exact_translators_while_keeping_same_id_variants() {
    let details = parse_details_html(
        r#"
            <div id="user-favorites-holder" data-post_id="42"></div>
            <div class="b-post__title"><h1>Movie</h1></div>
            <ul id="translators-list">
              <li class="b-translator__item" data-translator_id="111" data-camrip="0" data-ad="0" data-director="0">HDrezka Studio</li>
              <li class="b-translator__item b-translator__item" data-translator_id="111" data-camrip="0" data-ad="0" data-director="1">HDrezka Studio</li>
              <li class="b-translator__item" data-translator_id="111" data-camrip="0" data-ad="0" data-director="0">HDrezka Studio</li>
            </ul>
        "#,
        "https://example.test/films/42-movie.html",
    )
    .unwrap();

    assert_eq!(details.translators.len(), 2);
    assert_eq!(details.translators[0].id, 111);
    assert!(!details.translators[0].is_director_cut);
    assert_eq!(details.translators[1].id, 111);
    assert!(details.translators[1].is_director_cut);
}

#[test]
fn parse_details_large_html_fixture_throughput() {
    use std::time::{Duration, Instant};

    let html = build_large_details_html(80, 40, 10, 24, 60);
    assert!(html.len() > 40_000, "fixture should be large HTML");

    let iterations = 10;
    let start = Instant::now();
    let mut last = None;
    for _ in 0..iterations {
        let parsed = parse_details_html(
            &html,
            "https://example.test/series/9001-large-benchmark.html",
        )
        .unwrap();
        last = Some(parsed);
    }
    let elapsed = start.elapsed();

    let details = last.unwrap();
    assert_eq!(details.id, 9001);
    assert_eq!(details.actors_details.len(), 80);
    assert_eq!(details.translators.len(), 40);
    assert_eq!(details.schedules.len(), 10);
    assert_eq!(
        details
            .schedules
            .iter()
            .map(|group| group.items.len())
            .sum::<usize>(),
        240
    );
    assert_eq!(details.related.len(), 60);
    assert!(
        elapsed < Duration::from_secs(10),
        "parsing large details HTML {iterations} times took {elapsed:?}"
    );
}

#[test]
fn bench_parse_details_large_html() {
    use std::time::Instant;

    let html = build_large_details_html(80, 40, 10, 24, 60);
    let iterations = 20;
    let start = Instant::now();
    let mut total_items = 0usize;
    for _ in 0..iterations {
        let parsed = parse_details_html(
            &html,
            "https://example.test/series/9001-large-benchmark.html",
        )
        .unwrap();
        total_items += parsed.actors_details.len()
            + parsed.translators.len()
            + parsed.related.len()
            + parsed
                .schedules
                .iter()
                .map(|g| g.items.len())
                .sum::<usize>();
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(total_items, iterations * (80 + 40 + 60 + 240));
    eprintln!("BENCH details_large_20: {elapsed_ms:.3} ms");
}
