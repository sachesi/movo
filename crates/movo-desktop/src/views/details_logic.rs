use crate::i18n::tr;
use crate::ui::media_type_label;
use movo_core::client::models::{
    Episode, MediaDetails, MediaItem, ScheduleItem, Season, Translator,
};
use movo_core::storage::history::WatchHistoryEntry;

pub fn metadata_line(details: &MediaDetails) -> String {
    let mut parts = vec![media_type_label(details.media_type)];
    if let Some(year) = details.year {
        parts.push(year.to_string());
    }
    if let Some(duration) = details
        .duration
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        parts.push(duration.trim().to_owned());
    }
    if let Some(rating) = details.rating_rezka {
        parts.push(format!("Rezka {rating:.1}"));
    }
    // Itemized ratings already carry IMDb and KinoPoisk with vote counts.
    if details.ratings.is_empty() {
        if let Some(rating) = details.rating_imdb {
            parts.push(format!("IMDb {rating:.1}"));
        }
        if let Some(rating) = details.rating_kp {
            parts.push(format!("KinoPoisk {rating:.1}"));
        }
    }
    for rating in &details.ratings {
        let value = match rating.votes {
            Some(votes) => format!("{} {:.1} ({votes})", rating.name, rating.value),
            None => format!("{} {:.1}", rating.name, rating.value),
        };
        if !parts.contains(&value) {
            parts.push(value);
        }
    }
    parts.join(" · ")
}

pub fn translator_label(translator: &Translator, details: &MediaDetails) -> String {
    let mut text = if translator.is_premium {
        tr!("details-premium-item", name = translator.name.as_str())
    } else {
        translator.name.clone()
    };
    if let Some(rating) = details
        .voice_ratings
        .iter()
        .find(|voice| voice.title == translator.name)
    {
        text.push_str(&format!(" · {:.0}%", rating.rating));
    }
    text
}

pub fn season_title(season: &Season) -> String {
    if season.title.is_empty() {
        tr!("details-season-number", number = season.id)
    } else {
        season.title.clone()
    }
}

pub fn season_summary(total: usize, watched: usize) -> String {
    let count = tr!("details-episodes-count", count = total);
    if watched > 0 {
        format!(
            "{count} · {}",
            tr!("details-episodes-watched", watched = watched)
        )
    } else {
        count
    }
}

pub fn episode_chip_label(episode: &Episode, progress: Option<f32>) -> String {
    match progress {
        Some(fraction) => format!("{} · {:.0}%", episode.title, fraction * 100.0),
        None => episode.title.clone(),
    }
}

pub fn episode_tooltip(
    schedule: Option<&ScheduleItem>,
    is_continue: bool,
    is_watched: bool,
) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(item) = schedule {
        if !item.title.trim().is_empty() {
            parts.push(item.title.trim().to_owned());
        }
        if let Some(date) = item
            .date
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
        {
            parts.push(date.to_owned());
        }
    }
    if is_continue {
        parts.push(tr!("details-continue"));
    } else if is_watched {
        parts.push(tr!("details-watched"));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

pub fn sort_by_voice_rating(details: &mut MediaDetails) {
    let rating_of = |translator: &Translator| {
        details
            .voice_ratings
            .iter()
            .find(|voice| voice.title == translator.name)
            .map(|voice| voice.rating)
            .unwrap_or(f32::MIN)
    };
    let mut ordered: Vec<(Translator, f32)> = details
        .translators
        .iter()
        .map(|translator| (translator.clone(), rating_of(translator)))
        .collect();
    ordered.sort_by(|left, right| {
        right
            .1
            .partial_cmp(&left.1)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    details.translators = ordered
        .into_iter()
        .map(|(translator, _)| translator)
        .collect();
}

pub fn continue_point(
    resume: Option<&WatchHistoryEntry>,
    account_point: Option<(i64, i64)>,
    seasons: &[Season],
) -> Option<(i64, i64)> {
    if let Some(entry) = resume {
        return continue_from(
            (entry.season?, entry.episode?),
            entry.is_finished(),
            seasons,
        );
    }
    let at = account_point?;
    let watched = seasons
        .iter()
        .find(|season| season.id == at.0)?
        .episodes
        .iter()
        .find(|episode| episode.id == at.1)?
        .is_watched;
    continue_from(at, watched, seasons)
}

fn continue_from(at: (i64, i64), finished: bool, seasons: &[Season]) -> Option<(i64, i64)> {
    let episodes: Vec<(i64, i64)> = seasons
        .iter()
        .flat_map(|season| season.episodes.iter().map(move |ep| (season.id, ep.id)))
        .collect();
    let index = episodes.iter().position(|&candidate| candidate == at)?;
    let offset = usize::from(finished && index + 1 < episodes.len());
    Some(episodes[index + offset])
}

pub fn link_media(title: &str, url: &str) -> MediaItem {
    MediaItem {
        id: 0,
        title: title.to_owned(),
        orig_title: None,
        url: url.to_owned(),
        poster_url: None,
        year: None,
        category: None,
        rating: None,
        info: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{continue_point, metadata_line, season_title, sort_by_voice_rating};
    use movo_core::client::models::{
        Episode, MediaDetails, MediaType, Rating, Season, Translator, VoiceRating,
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
        use super::{episode_chip_label, episode_tooltip, season_summary};
        use movo_core::client::models::ScheduleItem;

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
}
