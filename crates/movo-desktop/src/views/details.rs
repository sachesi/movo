use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::{CardEntry, poster_box, poster_rail};
use crate::ui::states::{error_view, loading_view};
use crate::ui::{CONTENT_MAX_WIDTH, PAGE_MARGIN};
use crate::views::details_logic::{
    continue_point, episode_chip_label, episode_tooltip, link_media, metadata_line, season_summary,
    season_title, translator_label,
};
use crate::views::{LoadState, restore_scroll};
use meridian_toolkit::{paint, prelude::*, style::DIM};
use movo_core::client::details::schedule_item_for;
use movo_core::client::models::{
    FavoritesCollection, LinkedItem, MediaDetails, MediaType, Person, ScheduleGroup, Season,
    Translator,
};
use movo_core::storage::history::WatchHistoryEntry;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug)]
pub struct DetailsState {
    pub id: u64,
    pub request_id: u64,
    pub title_hint: String,
    pub url: String,
    pub data: LoadState<DetailsLoaded>,
    pub selected_translator: usize,
    pub expanded_season: Option<usize>,
    pub loading_episodes: bool,
    pub scroll_offset: f32,
}

#[derive(Debug, Clone)]
pub struct DetailsLoaded {
    pub details: MediaDetails,
    pub related_cards: Vec<CardEntry>,
    pub favorite_categories: Vec<FavoritesCollection>,
    pub resume: Option<WatchHistoryEntry>,
    pub account_point: Option<(i64, i64)>,
}

impl DetailsState {
    pub fn new(id: u64, title_hint: String, url: String) -> Self {
        Self {
            id,
            request_id: 0,
            title_hint,
            url,
            data: LoadState::Loading,
            selected_translator: 0,
            expanded_season: Some(0),
            loading_episodes: false,
            scroll_offset: 0.0,
        }
    }

    pub fn begin_load(&mut self) -> u64 {
        self.request_id = self.request_id.wrapping_add(1);
        self.data = LoadState::Loading;
        self.loading_episodes = false;
        self.request_id
    }

    pub fn loaded(&self) -> Option<&DetailsLoaded> {
        match &self.data {
            LoadState::Ready(loaded) => Some(loaded),
            _ => None,
        }
    }

    pub fn loaded_mut(&mut self) -> Option<&mut DetailsLoaded> {
        match &mut self.data {
            LoadState::Ready(loaded) => Some(loaded),
            _ => None,
        }
    }

    pub fn current_translator(&self) -> Option<&Translator> {
        self.loaded()?
            .details
            .translators
            .get(self.selected_translator)
    }

    pub fn is_series(&self) -> bool {
        self.loaded().is_some_and(|loaded| {
            loaded.details.media_type == MediaType::TVSeries || !loaded.details.seasons.is_empty()
        })
    }

    pub fn continue_target(&self) -> Option<(i64, i64)> {
        let loaded = self.loaded()?;
        continue_point(
            loaded.resume.as_ref(),
            loaded.account_point,
            &loaded.details.seasons,
        )
    }

    pub fn primary_series_target(&self) -> Option<(i64, i64)> {
        let loaded = self.loaded()?;
        self.continue_target().or_else(|| {
            let season = loaded.details.seasons.first()?;
            Some((season.id, season.episodes.first()?.id))
        })
    }

    pub fn align_season_to_resume(&mut self) {
        let Some((season_id, _)) = self.continue_target() else {
            self.expanded_season = Some(0);
            return;
        };
        if let Some(loaded) = self.loaded() {
            let index = loaded
                .details
                .seasons
                .iter()
                .position(|season| season.id == season_id)
                .unwrap_or(0);
            self.expanded_season = Some(index);
        }
    }

    pub fn toggle_season(&mut self, index: usize) {
        if self.expanded_season == Some(index) {
            self.expanded_season = None;
        } else {
            self.expanded_season = Some(index);
        }
    }
}

pub fn page(
    state: &DetailsState,
    posters: &PosterStore,
    narrow: bool,
    toolbar_h: f32,
    scroll_restore_gen: u64,
) -> Page<Message> {
    let title = state
        .loaded()
        .map(|loaded| loaded.details.title.clone())
        .unwrap_or_else(|| state.title_hint.clone());
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);

    let page_id = state.id;
    match &state.data {
        LoadState::Idle | LoadState::Loading => Page::new(loading_view(tr!("loading")))
            .title(title)
            .action(refresh)
            .key(("details", page_id)),
        LoadState::Error(message) => Page::new(error_view(
            tr!("details-failed"),
            message,
            Message::RefreshActive,
        ))
        .title(title)
        .action(refresh)
        .key(("details", page_id)),
        LoadState::Ready(loaded) => {
            let body = details_body(state, loaded, posters, narrow);
            let scrolled = restore_scroll(
                scroll(Axis::Down, body)
                    .scroll_insets(toolbar_h, 0.0)
                    .on_scrolled(move |offset| Message::DetailsScroll { page_id, offset }),
                state.scroll_offset,
                scroll_restore_gen,
            )
            .expand()
            .key(("details-scroll", page_id));
            Page::new(scrolled)
                .under_toolbar()
                .title(title)
                .action(refresh)
                .key(("details", page_id))
        }
    }
}

fn details_body(
    state: &DetailsState,
    loaded: &DetailsLoaded,
    posters: &PosterStore,
    narrow: bool,
) -> View<Message> {
    let details = &loaded.details;
    let mut blocks: Vec<View<Message>> = vec![hero_section(state, loaded, posters, narrow)];

    if let Some(playback) = playback_section(state, loaded) {
        blocks.push(playback);
    }
    if let Some(schedule) = schedule_section(state.id, details) {
        blocks.push(schedule);
    }
    if let Some(cast) = people_section(details) {
        blocks.push(cast);
    }
    if let Some(tags) = links_section(details) {
        blocks.push(tags);
    }
    if let Some(franchise) = franchise_section(details) {
        blocks.push(franchise);
    }

    let inner = column(blocks)
        .spacing(24.0)
        .clamp(CONTENT_MAX_WIDTH, 400.0)
        .margin(Insets::all(PAGE_MARGIN))
        .align(Align::Center, Align::Start);

    if loaded.related_cards.is_empty() {
        return inner.into();
    }

    let related_margin = if narrow { 16.0 } else { PAGE_MARGIN };
    let related = col![
        label(tr!("details-related"))
            .font(Font::TITLE)
            .align(Align::Start, Align::Start)
            .margin(Insets::x(related_margin)),
        poster_rail(
            &loaded.related_cards,
            posters.ready_paths(),
            narrow,
            ("details-related", state.id),
            Message::OpenMedia,
        ),
    ]
    .spacing(8.0)
    .margin(Insets::default().bottom(PAGE_MARGIN));

    col![inner, related].spacing(12.0).into()
}

fn hero_section(
    state: &DetailsState,
    loaded: &DetailsLoaded,
    posters: &PosterStore,
    narrow: bool,
) -> View<Message> {
    let details = &loaded.details;
    let poster_path = [
        details.poster_hq_url.as_deref(),
        details.poster_url.as_deref(),
    ]
    .into_iter()
    .flatten()
    .find_map(|url| posters.path(url))
    .map(Path::new);
    let poster = poster_box(poster_path, 200.0, 300.0, details.rating_rezka);
    let info = hero_info(state, loaded);

    if narrow {
        col![poster.align(Align::Center, Align::Start), info]
            .spacing(18.0)
            .into()
    } else {
        row![poster.align(Align::Start, Align::Start), info]
            .spacing(24.0)
            .align(Align::Fill, Align::Start)
            .into()
    }
}

fn hero_info(state: &DetailsState, loaded: &DetailsLoaded) -> View<Message> {
    let details = &loaded.details;
    let orig = details
        .orig_title
        .as_deref()
        .filter(|text| !text.is_empty() && *text != details.title)
        .map(|text| {
            label(text)
                .opacity(DIM)
                .wrap_words()
                .align(Align::Start, Align::Start)
        });
    let meta = label(metadata_line(details))
        .font(Font::SMALL)
        .opacity(DIM)
        .wrap()
        .align(Align::Start, Align::Start);
    let genres = (details.genre_links.is_empty() && !details.genres.is_empty()).then(|| {
        label(tr!("details-genres-line", list = details.genres.join(", ")))
            .font(Font::SMALL)
            .opacity(DIM)
            .wrap()
            .align(Align::Start, Align::Start)
    });
    let countries =
        (details.country_links.is_empty() && !details.countries.is_empty()).then(|| {
            label(tr!(
                "details-country-line",
                list = details.countries.join(", ")
            ))
            .font(Font::SMALL)
            .opacity(DIM)
            .wrap()
            .align(Align::Start, Align::Start)
        });
    let description = (!details.description.trim().is_empty()).then(|| {
        label(details.description.trim())
            .wrap()
            .selectable()
            .align(Align::Start, Align::Start)
    });

    col![
        label(&details.title)
            .font(Font::LARGE_TITLE)
            .wrap_words()
            .selectable()
            .align(Align::Start, Align::Start),
        ..orig,
        meta,
        action_bar(state, loaded),
        ..genres,
        ..countries,
        ..description,
    ]
    .spacing(10.0)
    .expand_width()
    .into()
}

fn action_bar(state: &DetailsState, loaded: &DetailsLoaded) -> View<Message> {
    let details = &loaded.details;
    let is_series = state.is_series();
    let has_resume = if is_series {
        state.continue_target().is_some()
    } else {
        loaded.resume.is_some()
    };
    let can_play = if is_series {
        state.primary_series_target().is_some() && !details.translators.is_empty()
    } else {
        !details.translators.is_empty()
    };
    let primary_label = if has_resume {
        tr!("details-continue")
    } else {
        tr!("details-watch")
    };
    let watch_btn = button(primary_label)
        .suggested()
        .enabled(can_play)
        .on_press(Message::DetailsPlayPrimary(state.id));

    let trailer_btn = details
        .has_trailer
        .then(|| button(tr!("details-trailer")).on_press(Message::DetailsOpenTrailer(state.id)));

    let in_favorites = !details.favorite_category_ids.is_empty();
    let fav_btn = button(tr!("details-favorite"))
        .active(in_favorites)
        .on_press(Message::DetailsOpenFavorites(state.id));

    let rate_label = if details.has_posted_rating {
        tr!("details-rated")
    } else {
        tr!("details-rate")
    };
    let rate_btn = button(rate_label).on_press(Message::DetailsOpenRating(state.id));
    let comments_btn =
        button(tr!("details-comments")).on_press(Message::DetailsOpenComments(state.id));

    wrap_box![watch_btn, ..trailer_btn, fav_btn, rate_btn, comments_btn]
        .spacing(8.0)
        .align(Align::Start, Align::Start)
        .into()
}

fn playback_section(state: &DetailsState, loaded: &DetailsLoaded) -> Option<View<Message>> {
    let details = &loaded.details;
    if details.translators.is_empty() && details.seasons.is_empty() {
        return None;
    }
    let page_id = state.id;
    let mut rows: Vec<View<Message>> = Vec::new();
    if !details.translators.is_empty() {
        let names: Vec<String> = details
            .translators
            .iter()
            .map(|translator| translator_label(translator, details))
            .collect();
        let chosen = state.selected_translator.min(names.len().saturating_sub(1));
        rows.push(
            combo_row(tr!("details-voice-over"), names, chosen, move |index| {
                Message::DetailsSelectTranslator { page_id, index }
            })
            .into(),
        );
    }

    if !state.loading_episodes {
        let continue_at = state.continue_target();
        for (index, season) in details.seasons.iter().enumerate() {
            rows.push(season_expander_row(
                page_id,
                index,
                state.expanded_season == Some(index),
                season,
                loaded,
                continue_at,
            ));
        }
    }

    let mut sec = section(tr!("details-playback")).rows(rows);
    if state.loading_episodes {
        sec = sec.content(
            row![
                spinner().min_size(20.0, 20.0),
                label(tr!("loading")).opacity(DIM)
            ]
            .spacing(10.0)
            .margin(Insets::y(8.0)),
        );
    }
    Some(sec.into())
}

fn season_expander_row(
    page_id: u64,
    index: usize,
    expanded: bool,
    season: &Season,
    loaded: &DetailsLoaded,
    continue_at: Option<(i64, i64)>,
) -> View<Message> {
    let watched = season.episodes.iter().filter(|ep| ep.is_watched).count();
    let chips: Vec<View<Message>> = season
        .episodes
        .iter()
        .map(|episode| episode_chip(page_id, season.id, episode, loaded, continue_at))
        .collect();
    let body: View<Message> = overlay![
        wrap_box(chips)
            .spacing(8.0)
            .margin(Insets {
                top: 10.0,
                right: 16.0,
                bottom: 12.0,
                left: 0.0,
            })
            .align(Align::Start, Align::Start)
    ]
    .into();

    expander_row(season_title(season), [body])
        .subtitle(season_summary(season.episodes.len(), watched))
        .on_expand(expanded, Message::DetailsToggleSeason { page_id, index })
        .key(("season", season.id))
        .into()
}

fn episode_chip(
    page_id: u64,
    season_id: i64,
    episode: &movo_core::client::models::Episode,
    loaded: &DetailsLoaded,
    continue_at: Option<(i64, i64)>,
) -> View<Message> {
    let is_continue = continue_at == Some((season_id, episode.id));
    let local_fraction = loaded
        .resume
        .as_ref()
        .filter(|entry| {
            entry.season == Some(season_id)
                && entry.episode == Some(episode.id)
                && entry.duration_secs > 0.0
                && entry.position_secs > 1.0
        })
        .map(|entry| (entry.position_secs / entry.duration_secs).clamp(0.0, 1.0) as f32);

    let title = episode_chip_label(episode, local_fraction);
    let schedule = schedule_item_for(&loaded.details.schedules, season_id, episode.id);
    let tip = episode_tooltip(schedule, is_continue, episode.is_watched);
    let play_msg = Message::DetailsPlay {
        page_id,
        season: Some(season_id),
        episode: Some(episode.id),
    };

    button(title)
        .small()
        .when(is_continue, |btn| {
            btn.icon("media-playback-start-symbolic").suggested()
        })
        .when(episode.is_watched && !is_continue, |btn| {
            btn.icon("object-select-symbolic")
        })
        .on_press(play_msg)
        .when(episode.is_watched && !is_continue, |btn| btn.opacity(DIM))
        .when_some(tip, Button::tooltip)
        .key((season_id, episode.id))
        .into()
}

fn schedule_section(page_id: u64, details: &MediaDetails) -> Option<View<Message>> {
    let groups: Vec<View<Message>> = details
        .schedules
        .iter()
        .enumerate()
        .filter(|(_, group)| !group.items.is_empty())
        .map(|(idx, group)| schedule_group_expander(page_id, idx, group))
        .collect();
    (!groups.is_empty()).then(|| section(tr!("details-schedule")).rows(groups).into())
}

fn schedule_group_expander(page_id: u64, idx: usize, group: &ScheduleGroup) -> View<Message> {
    let watched = group.items.iter().filter(|item| item.is_watched).count();
    let heading = if group.name.trim().is_empty() {
        tr!("details-schedule")
    } else {
        group.name.clone()
    };
    let rows: Vec<View<Message>> = group
        .items
        .iter()
        .map(|item| {
            let title = if item.title.is_empty() {
                item.episode.clone()
            } else {
                format!("{} · {}", item.episode, item.title)
            };
            let subtitle = [item.date.as_deref(), item.release_status.as_deref()]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");

            let watched_btn = (!item.id.is_empty()).then(|| {
                icon_button(
                    if item.is_watched {
                        "object-select-symbolic"
                    } else {
                        "media-record-symbolic"
                    },
                    tr!("details-toggle-watched"),
                )
                .flat()
                .when(item.is_watched, |btn| btn.foreground(paint::ACCENT_TEXT))
                .on_press(Message::DetailsToggleScheduleWatched {
                    page_id,
                    id: item.id.clone(),
                })
            });
            list_row(title)
                .when(!subtitle.is_empty(), |row| row.subtitle(subtitle))
                .when_some(watched_btn, ListRow::suffix)
                .when(item.is_watched, |row| row.opacity(DIM))
                .key(("sched", item.id.clone(), item.episode.clone()))
                .into()
        })
        .collect();

    expander_row(heading, rows)
        .subtitle(season_summary(group.items.len(), watched))
        .default_expanded(false)
        .key(("sched-group", idx, group.name.clone()))
        .into()
}

fn people_section(details: &MediaDetails) -> Option<View<Message>> {
    if details.directors_details.is_empty() && details.actors_details.is_empty() {
        return None;
    }
    let mut blocks: Vec<View<Message>> = Vec::new();
    if !details.directors_details.is_empty() {
        blocks.push(person_group(
            tr!("details-director"),
            &details.directors_details,
        ));
    }
    if !details.actors_details.is_empty() {
        blocks.push(person_group(tr!("details-cast"), &details.actors_details));
    }
    Some(column(blocks).spacing(12.0).into())
}

fn person_group(heading: String, people: &[Person]) -> View<Message> {
    let chips = people.iter().map(|person| {
        button(&person.name)
            .small()
            .on_press(Message::OpenActor {
                name: person.name.clone(),
                url: person.url.clone(),
            })
            .key(person.url.clone())
    });
    section(heading)
        .content(wrap_box(chips).spacing(6.0))
        .into()
}

fn links_section(details: &MediaDetails) -> Option<View<Message>> {
    let groups: [(String, &[LinkedItem]); 4] = [
        (tr!("details-genres"), &details.genre_links),
        (tr!("details-countries"), &details.country_links),
        (tr!("details-collections"), &details.from_collections),
        (tr!("details-included-in"), &details.included_in),
    ];
    let rendered: Vec<View<Message>> = groups
        .into_iter()
        .filter(|(_, items)| !items.is_empty())
        .map(|(heading, items)| {
            let chips = items.iter().map(|item| {
                button(&item.name)
                    .small()
                    .on_press(Message::OpenPath {
                        title: item.name.clone(),
                        path: item.url.clone(),
                    })
                    .key(item.url.clone())
            });
            section(heading)
                .content(wrap_box(chips).spacing(6.0))
                .into()
        })
        .collect();
    (!rendered.is_empty()).then(|| column(rendered).spacing(12.0).into())
}

fn franchise_section(details: &MediaDetails) -> Option<View<Message>> {
    if details.franchises.is_empty() {
        return None;
    }
    let rows: Vec<View<Message>> = details
        .franchises
        .iter()
        .map(|part| {
            if part.is_current {
                list_row(&part.title)
                    .suffix(icon("object-select-symbolic", 16.0).color(paint::ACCENT_TEXT))
                    .key(part.url.clone())
                    .into_view()
            } else {
                list_row(&part.title)
                    .suffix(icon("go-next-symbolic", 16.0).opacity(DIM))
                    .on_press(Message::OpenMedia(Arc::new(link_media(
                        &part.title,
                        &part.url,
                    ))))
                    .key(part.url.clone())
                    .into_view()
            }
        })
        .collect();
    if rows.len() > 5 {
        let count = rows.len();
        let row = expander_row(tr!("details-parts-count", count = count), rows)
            .default_expanded(false)
            .key("franchise-expander");
        Some(section(tr!("details-franchise")).rows([row]).into())
    } else {
        Some(section(tr!("details-franchise")).rows(rows).into())
    }
}
