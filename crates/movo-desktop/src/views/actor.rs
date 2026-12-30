use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::PAGE_MARGIN;
use crate::ui::cards::poster_box;
use crate::ui::states::{error_view, loading_view};
use crate::views::{LoadState, restore_scroll};
use meridian_toolkit::{prelude::*, style::DIM};
use movo_core::client::models::ActorDetails;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug)]
pub struct ActorState {
    pub id: u64,
    pub name_hint: String,
    pub url: String,
    pub data: LoadState<ActorDetails>,
    pub scroll_offset: f32,
}

impl ActorState {
    pub fn new(id: u64, name_hint: String, url: String) -> Self {
        Self {
            id,
            name_hint,
            url,
            data: LoadState::Loading,
            scroll_offset: 0.0,
        }
    }
}

pub fn page(
    state: &ActorState,
    posters: &PosterStore,
    toolbar_h: f32,
    scroll_restore_gen: u64,
) -> Page<Message> {
    let title = match &state.data {
        LoadState::Ready(actor) if !actor.name.is_empty() => actor.name.clone(),
        _ if !state.name_hint.is_empty() => state.name_hint.clone(),
        _ => tr!("actor-profile"),
    };

    match &state.data {
        LoadState::Idle | LoadState::Loading => Page::new(loading_view(tr!("loading")))
            .title(title)
            .key(("actor", state.id)),
        LoadState::Error(message) => Page::new(error_view(
            tr!("actor-profile"),
            message,
            Message::RefreshActive,
        ))
        .title(title)
        .key(("actor", state.id)),
        LoadState::Ready(actor) => {
            let page_id = state.id;
            let body = actor_body(actor, posters);
            let scrolled = restore_scroll(
                scroll(Axis::Down, body)
                    .scroll_insets(toolbar_h, 0.0)
                    .on_scrolled(move |offset| Message::ActorScroll { page_id, offset }),
                state.scroll_offset,
                scroll_restore_gen,
            )
            .expand()
            .key(("actor-scroll", page_id));
            Page::new(scrolled)
                .under_toolbar()
                .title(title)
                .key(("actor", state.id))
        }
    }
}

fn actor_body(actor: &ActorDetails, posters: &PosterStore) -> View<Message> {
    let mut blocks: Vec<View<Message>> = vec![actor_header(actor, posters)];
    if !actor.roles.is_empty() {
        let rows = actor.roles.iter().map(|role| {
            list_row(&role.name)
                .subtitle(&role.info)
                .key(role.name.clone())
        });
        blocks.push(section(tr!("actor-roles")).rows(rows).into());
    }
    if !actor.films.is_empty() {
        let rows = actor.films.iter().map(|film| {
            let mut row = list_row(&film.title)
                .suffix(icon("go-next-symbolic", 16.0).opacity(DIM))
                .on_press(Message::OpenMedia(Arc::new(film.clone())))
                .key(film.url.clone());
            if let Some(info) = film.info.as_deref() {
                row = row.subtitle(info);
            }
            row
        });
        blocks.push(section(tr!("actor-filmography")).rows(rows).into());
    }
    column(blocks)
        .spacing(20.0)
        .clamp(700.0, 400.0)
        .margin(Insets::all(PAGE_MARGIN))
        .align(Align::Center, Align::Start)
        .into()
}

fn actor_header(actor: &ActorDetails, posters: &PosterStore) -> View<Message> {
    let photo_path = actor
        .photo_url
        .as_deref()
        .and_then(|url| posters.path(url))
        .map(Path::new);
    let photo = poster_box(photo_path, 120.0, 168.0, None);
    let facts: Vec<View<Message>> = [
        actor.original_name.clone(),
        (!actor.careers.is_empty()).then(|| actor.careers.join(", ")),
        actor.birth_date.clone(),
        actor.birth_place.clone(),
        actor.height.clone(),
    ]
    .into_iter()
    .flatten()
    .map(|line| {
        label(line)
            .opacity(DIM)
            .wrap()
            .align(Align::Start, Align::Start)
            .into()
    })
    .collect();

    row![
        photo,
        col![
            label(&actor.name)
                .font(Font::LARGE_TITLE)
                .wrap_words()
                .align(Align::Start, Align::Start),
            ..facts
        ]
        .spacing(6.0)
        .expand_width(),
    ]
    .spacing(18.0)
    .align(Align::Fill, Align::Start)
    .into()
}
