use super::{
    continue_point, episode_chip_label, episode_tooltip, metadata_line, season_summary,
    season_title, sort_by_voice_rating,
};
use movo_core::client::models::{
    Episode, MediaDetails, MediaType, Rating, ScheduleItem, Season, Translator, VoiceRating,
};
use movo_core::storage::history::WatchHistoryEntry;

fn sample_details() -> MediaDetails {
    MediaDetails {
        id: 1,
        title: "Test".to_owned(),
        orig_title: None,
        url: "/series/1-test.html".to_owned(),
        poster_url: None,
        poster_hq_url: None,
        description: String::new(),
        year: Some(2024),
        media_type: MediaType::TVSeries,
        rating_rezka: None,
        rating_imdb: Some(8.4),
        rating_kp: None,
        genres: Vec::new(),
        countries: Vec::new(),
        directors: Vec::new(),
        actors: Vec::new(),
        duration: None,
        translators: Vec::new(),
        seasons: Vec::new(),
        franchises: Vec::new(),
        genre_links: Vec::new(),
        country_links: Vec::new(),
        directors_details: Vec::new(),
        actors_details: Vec::new(),
        ratings: vec![Rating {
            name: "IMDb".to_owned(),
            value: 8.4,
            votes: Some(1200),
            url: None,
        }],
        voice_ratings: Vec::new(),
        schedules: Vec::new(),
        related: Vec::new(),
        included_in: Vec::new(),
        from_collections: Vec::new(),
        has_trailer: false,
        has_posted_rating: false,
        favorite_category_ids: Vec::new(),
    }
}

#[test]
fn metadata_does_not_duplicate_imdb_when_itemized() {
    let line = metadata_line(&sample_details());
    assert_eq!(line.matches("IMDb").count(), 1);
    assert!(line.starts_with("TV Series · 2024"));
}

#[test]
fn voice_ratings_sort_highest_first() {
    let mut details = sample_details();
    details.translators = vec![
        Translator {
            id: 1,
            name: "Low".to_owned(),
            is_premium: false,
            is_camrip: false,
            has_ads: false,
            is_director_cut: false,
        },
        Translator {
            id: 2,
            name: "High".to_owned(),
            is_premium: false,
            is_camrip: false,
            has_ads: false,
            is_director_cut: false,
        },
        Translator {
            id: 3,
            name: "Unrated".to_owned(),
            is_premium: false,
            is_camrip: false,
            has_ads: false,
            is_director_cut: false,
        },
    ];
    details.voice_ratings = vec![
        VoiceRating {
            title: "Low".to_owned(),
            rating: 12.0,
        },
        VoiceRating {
            title: "High".to_owned(),
            rating: 88.0,
        },
    ];
    sort_by_voice_rating(&mut details);
    let names: Vec<&str> = details
        .translators
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(names, ["High", "Low", "Unrated"]);
}

#[test]
fn continue_point_advances_across_seasons_when_finished() {
    let seasons = vec![
        Season {
            id: 1,
            title: String::new(),
            episodes: vec![Episode {
                id: 1,
                season_id: 1,
                title: "E1".to_owned(),
                watch_id: None,
                is_watched: true,
            }],
        },
        Season {
            id: 2,
            title: String::new(),
            episodes: vec![Episode {
                id: 1,
                season_id: 2,
                title: "E1".to_owned(),
                watch_id: None,
                is_watched: false,
            }],
        },
    ];
    let finished = WatchHistoryEntry {
        media_id: 1,
        title: String::new(),
        orig_title: None,
        url: String::new(),
        poster_url: None,
        media_type: MediaType::TVSeries,
        season: Some(1),
        episode: Some(1),
        episode_title: None,
        translator_id: None,
        translator_name: None,
        position_secs: 98.0,
        duration_secs: 100.0,
        updated_at: movo_core::storage::history::now_utc(),
    };
    assert_eq!(
        continue_point(Some(&finished), None, &seasons),
        Some((2, 1))
    );
    assert_eq!(continue_point(None, Some((1, 1)), &seasons), Some((2, 1)));
    assert_eq!(season_title(&seasons[0]), "Season 1");
}

#[test]
fn season_summary_and_episode_helpers_stay_concise() {
    assert_eq!(season_summary(1, 0), "1 episode");
    assert_eq!(season_summary(12, 4), "12 episodes · 4 watched");

    let ep = Episode {
        id: 3,
        season_id: 1,
        title: "Серия 3".to_owned(),
        watch_id: None,
        is_watched: false,
    };
    assert_eq!(episode_chip_label(&ep, None), "Серия 3");
    assert_eq!(episode_chip_label(&ep, Some(0.45)), "Серия 3 · 45%");

    let sched = ScheduleItem {
        id: "1".to_owned(),
        episode: "3 серия".to_owned(),
        title: "Pilot".to_owned(),
        original_title: None,
        date: Some("4 Jan 2024".to_owned()),
        release_status: None,
        is_released: true,
        is_watched: false,
    };
    assert_eq!(
        episode_tooltip(Some(&sched), true, false).as_deref(),
        Some("Pilot · 4 Jan 2024 · Continue")
    );
    assert_eq!(episode_tooltip(None, false, false), None);
}
