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
mod tests;
