use super::super::catalog::{has_class, trimmed_text};
use super::super::models::{ScheduleGroup, ScheduleItem, Season};
use scraper::{ElementRef, Html, Node};
use std::collections::HashMap;

/// Words the provider puts next to a season or an episode number, in the
/// languages it serves.
const SEASON_LABELS: [&str; 2] = ["season", "сезон"];
const EPISODE_LABELS: [&str; 5] = ["episode", "серия", "серія", "эпизод", "епізод"];

/// The season and episode numbers a provider label names, as in
/// "1 сезон 3 серия" or "Season 1 Episode 3"; each is absent when the label
/// does not state it.
pub fn labelled_position(text: &str) -> (Option<i64>, Option<i64>) {
    let lower = text.to_lowercase();
    let tokens: Vec<&str> = lower
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect();
    let mut season = None;
    let mut episode = None;
    let mut taken_index: Option<usize> = None;
    for (index, token) in tokens.iter().enumerate() {
        let slot = if SEASON_LABELS.contains(token) {
            &mut season
        } else if EPISODE_LABELS.contains(token) {
            &mut episode
        } else {
            continue;
        };
        if slot.is_some() {
            continue;
        }
        // The number precedes its label in Russian and follows it in English;
        // a number already claimed by the other label is never reused.
        let before = index
            .checked_sub(1)
            .filter(|&at| taken_index != Some(at))
            .and_then(|at| tokens[at].parse::<i64>().ok().map(|number| (at, number)));
        let after = tokens
            .get(index + 1)
            .filter(|_| taken_index != Some(index + 1))
            .and_then(|next| next.parse::<i64>().ok())
            .map(|number| (index + 1, number));
        if let Some((at, number)) = before.or(after) {
            taken_index = Some(at);
            *slot = Some(number);
            if season.is_some() && episode.is_some() {
                break;
            }
        }
    }
    (season, episode)
}

/// Where a schedule row sits: the row names both numbers, or only the episode
/// under a block titled with the season.
fn schedule_position_with_group(group_season: Option<i64>, label: &str) -> Option<(i64, i64)> {
    let (season, episode) = labelled_position(label);
    Some((season.or(group_season)?, episode?))
}

/// The schedule row of an episode, if the provider lists it.
pub fn schedule_item_for(
    schedules: &[ScheduleGroup],
    season: i64,
    episode: i64,
) -> Option<&ScheduleItem> {
    for group in schedules {
        let group_season = labelled_position(&group.name).0;
        for item in &group.items {
            if schedule_position_with_group(group_season, &item.episode) == Some((season, episode))
            {
                return Some(item);
            }
        }
    }
    None
}

/// Carries the schedule's watched state onto the episodes it lists. The
/// episode list itself never says which episodes were watched; the provider
/// keeps that on the schedule rows of the title's page.
pub fn mark_scheduled(seasons: &mut [Season], schedules: &[ScheduleGroup]) {
    let mut rows = HashMap::new();
    for group in schedules {
        let group_season = labelled_position(&group.name).0;
        for item in &group.items {
            if let Some(at) = schedule_position_with_group(group_season, &item.episode) {
                rows.insert(at, item);
            }
        }
    }
    if rows.is_empty() {
        return;
    }
    for season in seasons.iter_mut() {
        for episode in season.episodes.iter_mut() {
            if let Some(item) = rows.get(&(season.id, episode.id)) {
                if !item.id.is_empty() {
                    episode.watch_id = Some(item.id.clone());
                }
                episode.is_watched = item.is_watched;
            }
        }
    }
}

pub(super) fn parse_schedules(document: &Html) -> Vec<ScheduleGroup> {
    let mut groups = Vec::new();
    for node in document.root_element().descendants() {
        if let Some(el) = ElementRef::wrap(node) {
            if has_class(el, "b-post__schedule_block") {
                groups.push(parse_schedule_block(el));
            }
        }
    }
    groups
}

pub(super) fn parse_schedule_block(table: ElementRef<'_>) -> ScheduleGroup {
    let mut name = String::new();
    let mut items = Vec::new();
    let mut stack = vec![table];

    while let Some(el) = stack.pop() {
        if el.value().name() == "tr" {
            if let Some(item) = parse_schedule_row(el) {
                items.push(item);
            }
            continue;
        }
        if name.is_empty() && has_class(el, "b-post__schedule_block_title") {
            for sub in el.descendants().skip(1) {
                if let Some(title_el) = ElementRef::wrap(sub) {
                    if has_class(title_el, "title") {
                        name = trimmed_text(title_el);
                        break;
                    }
                }
            }
            continue;
        }
        let start = stack.len();
        for child in el.children() {
            if let Some(child_el) = ElementRef::wrap(child) {
                stack.push(child_el);
            }
        }
        stack[start..].reverse();
    }

    ScheduleGroup { name, items }
}

fn parse_schedule_row(row: ElementRef<'_>) -> Option<ScheduleItem> {
    let mut cells: [Option<ElementRef<'_>>; 5] = [None; 5];
    let mut count = 0usize;
    for child in row.children() {
        if let Some(el) = ElementRef::wrap(child) {
            if el.value().name() == "td" {
                if count < cells.len() {
                    cells[count] = Some(el);
                }
                count += 1;
            }
        }
    }
    if count <= 2 {
        return None;
    }

    let c0 = cells[0]?;
    let c1 = cells[1]?;
    let c2 = cells[2]?;

    let mut bold_el: Option<ElementRef<'_>> = None;
    let mut span_el: Option<ElementRef<'_>> = None;
    for el in c1.descendants().skip(1).filter_map(ElementRef::wrap) {
        match el.value().name() {
            "b" if bold_el.is_none() => bold_el = Some(el),
            "span" if span_el.is_none() => span_el = Some(el),
            _ => {}
        }
        if bold_el.is_some() && span_el.is_some() {
            break;
        }
    }

    let watch = c2.descendants().skip(1).find_map(|node| {
        let el = ElementRef::wrap(node)?;
        (el.value().name() == "i" && el.value().attr("data-id").is_some()).then_some(el)
    });

    let status_cell = cells[4];
    let release_status = status_cell
        .map(trimmed_text)
        .filter(|text| !text.is_empty());
    let is_released = status_cell.is_some_and(has_release_marker);

    Some(ScheduleItem {
        id: watch
            .and_then(|node| node.value().attr("data-id"))
            .unwrap_or_default()
            .to_string(),
        episode: trimmed_text(c0),
        title: bold_el
            .map(trimmed_text)
            .unwrap_or_else(|| trimmed_text(c1)),
        original_title: span_el.map(trimmed_text),
        date: cells[3].map(trimmed_text),
        release_status,
        is_released,
        is_watched: watch.is_some_and(|node| {
            node.value()
                .attr("class")
                .is_some_and(|value| value.contains("watched"))
        }),
    })
}

fn has_release_marker(cell: ElementRef<'_>) -> bool {
    cell.descendants().skip(1).any(|node| match node.value() {
        Node::Element(el) => el
            .attrs()
            .any(|(_, value)| value.contains("check") || value.contains("exists-episode")),
        Node::Text(text) => text.contains("check") || text.contains("exists-episode"),
        _ => false,
    })
}

#[cfg(test)]
mod tests;
