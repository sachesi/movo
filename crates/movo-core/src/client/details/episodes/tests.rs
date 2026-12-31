use super::{parse_episodes_html, read_episodes, Episodes};

#[test]
fn a_refusal_keeps_the_providers_reason() {
    let reply =
        read_episodes(r#"{"success":false,"message":"Не удалось найти выбранную озвучку"}"#);

    assert!(
        matches!(reply, Ok(Episodes::Refused(reason)) if reason == "Не удалось найти выбранную озвучку")
    );
}

#[test]
fn a_listing_reads_its_seasons() {
    let reply = read_episodes(
        r#"{"success":true,"message":"","seasons":"<li class=\"b-simple_season__item\" data-tab_id=\"1\">Сезон 1</li>","episodes":"<li class=\"b-simple_episode__item\" data-season_id=\"1\" data-episode_id=\"1\">Серия 1</li>"}"#,
    );

    assert!(
        matches!(reply, Ok(Episodes::Listed(seasons)) if seasons.len() == 1 && seasons[0].episodes.len() == 1)
    );
}

#[test]
fn duplicate_season_and_episode_ids_are_deduplicated() {
    let seasons = parse_episodes_html(
        r#"
            <li class="b-simple_season__item" data-tab_id="1">Сезон 1</li>
            <li class="b-simple_season__item" data-tab_id="1">Сезон 1 (дубль)</li>
        "#,
        r#"
            <li class="b-simple_episode__item" data-season_id="1" data-episode_id="1">Серия 1</li>
            <li class="b-simple_episode__item" data-season_id="1" data-episode_id="2">Серия 2</li>
            <li class="b-simple_episode__item" data-season_id="1" data-episode_id="2">Серия 2 (дубль)</li>
        "#,
    );

    assert_eq!(seasons.len(), 1);
    assert_eq!(
        seasons[0]
            .episodes
            .iter()
            .map(|ep| ep.id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );

    let fallback = parse_episodes_html(
        "",
        r#"
            <li class="b-simple_episode__item" data-episode_id="1">Серия 1</li>
            <li class="b-simple_episode__item" data-episode_id="1">Серия 1 (дубль)</li>
        "#,
    );
    assert_eq!(fallback.len(), 1);
    assert_eq!(
        fallback[0]
            .episodes
            .iter()
            .map(|ep| ep.id)
            .collect::<Vec<_>>(),
        vec![1]
    );
}
