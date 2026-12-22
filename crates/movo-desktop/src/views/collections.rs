use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::poster_grid;
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
use crate::ui::states::{error_view, loading_view};
use crate::views::PagedItems;
use meridian_toolkit::{TOOLBAR, prelude::*};
use movo_core::client::models::{Collection, MediaItem};

#[derive(Debug, Default)]
pub struct CollectionsState {
    pub paged: PagedItems,
}

pub fn collections_to_media(collections: Vec<Collection>) -> Vec<MediaItem> {
    collections
        .into_iter()
        .map(|collection| MediaItem {
            id: 0,
            title: collection.title,
            orig_title: None,
            url: collection.url,
            poster_url: collection.image_url,
            year: None,
            category: None,
            rating: None,
            info: Some(tr!("titles-count", count = collection.count)),
        })
        .collect()
}

pub fn page(
    state: &CollectionsState,
    posters: &PosterStore,
    narrow: bool,
    bottom_bar: bool,
) -> Page<Message> {
    let title = tr!("nav-collections");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);
    let clearance = if bottom_bar {
        NARROW_BAR_CLEARANCE
    } else {
        0.0
    };

    if state.paged.loading && state.paged.items.is_empty() {
        return Page::new(loading_view(tr!("collections-loading")))
            .title(title)
            .action(refresh);
    }
    if let Some(error) = &state.paged.error {
        return Page::new(error_view(
            tr!("collections-failed"),
            error,
            Message::RefreshActive,
        ))
        .title(title)
        .action(refresh);
    }
    if state.paged.items.is_empty() && state.paged.loaded_once {
        return Page::new(empty_state("view-grid-symbolic", tr!("collections-empty")))
            .title(title)
            .action(refresh);
    }

    let grid = poster_grid(
        &state.paged,
        posters.ready_paths(),
        narrow,
        TOOLBAR,
        clearance,
        |item| Message::OpenPath {
            title: item.title.clone(),
            path: item.url.clone(),
        },
        Message::CollectionsScroll,
    );

    Page::new(grid).under_toolbar().title(title).action(refresh)
}
