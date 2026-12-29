use super::{labelled_position, mark_scheduled};
use crate::client::details::episodes::parse_episodes_html;
use crate::client::models::{ScheduleGroup, ScheduleItem};

#[test]
fn labels_are_read_in_either_word_order() {
    assert_eq!(labelled_position("1 сезон 3 серия"), (Some(1), Some(3)));
    assert_eq!(labelled_position("Season 1 Episode 3"), (Some(1), Some(3)));
    assert_eq!(labelled_position("Сезон 2, епізод 12"), (Some(2), Some(12)));
    assert_eq!(labelled_position("3 серия"), (None, Some(3)));
    assert_eq!(
        labelled_position("1 сезон 2 серия (Кириллица) смотреть ещё 14 серий в 1 сезоне"),
        (Some(1), Some(2))
    );
    assert_eq!(labelled_position("Украинский дубляж"), (None, None));
}

#[test]
fn schedule_rows_mark_the_episodes_they_name() {
    let row = |episode: &str, id: &str, watched: bool| ScheduleItem {
        id: id.to_string(),
        episode: episode.to_string(),
        title: String::new(),
        original_title: None,
        date: None,
        release_status: None,
        is_released: true,
        is_watched: watched,
    };
    let schedules = vec![
        ScheduleGroup {
            name: "2 сезон".to_string(),
            items: vec![row("1 серия", "w21", true)],
        },
        ScheduleGroup {
            name: String::new(),
            items: vec![
                row("1 сезон 2 серия", "w12", true),
                row("1 сезон 1 серия", "", false),
            ],
        },
    ];
    let mut seasons = parse_episodes_html(
        r#"<li class="b-simple_season__item" data-tab_id="1">1</li><li class="b-simple_season__item" data-tab_id="2">2</li>"#,
        r#"<li class="b-simple_episode__item" data-season_id="1" data-episode_id="1">1</li>
               <li class="b-simple_episode__item" data-season_id="1" data-episode_id="2">2</li>
               <li class="b-simple_episode__item" data-season_id="1" data-episode_id="3">3</li>
               <li class="b-simple_episode__item" data-season_id="2" data-episode_id="1">1</li>"#,
    );
    mark_scheduled(&mut seasons, &schedules);
    let first = &seasons[0].episodes;
    assert!(!first[0].is_watched && first[0].watch_id.is_none());
    assert!(first[1].is_watched && first[1].watch_id.as_deref() == Some("w12"));
    assert!(!first[2].is_watched && first[2].watch_id.is_none());
    assert!(seasons[1].episodes[0].is_watched);
    assert_eq!(seasons[1].episodes[0].watch_id.as_deref(), Some("w21"));
}

#[test]
fn parse_schedules_finds_nested_title_bold_and_original_span() {
    let html = r#"
        <div class="b-post__schedule_block">
          <div class="b-post__schedule_block_title"><span class="title">Season 1</span></div>
          <table>
            <tr>
              <td>1 серия</td>
              <td><div><b>Pilot</b></div><p><span>Original Pilot</span></p></td>
              <td><i data-id="w1"></i></td>
              <td>1 Jan</td>
              <td><span class="exists-episode">✓</span></td>
            </tr>
          </table>
        </div>
    "#;
    let document = scraper::Html::parse_document(html);
    let groups = super::parse_schedules(&document);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].items[0].title, "Pilot");
    assert_eq!(
        groups[0].items[0].original_title.as_deref(),
        Some("Original Pilot")
    );
}
