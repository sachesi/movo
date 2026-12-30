use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::cards::poster_grid;
use crate::ui::states::{error_view, loading_view};
use crate::views::PagedItems;
use meridian_toolkit::prelude::*;

#[derive(Debug)]
pub struct ListingState {
    pub id: u64,
    pub title: String,
    pub path: String,
    pub paged: PagedItems,
}

impl ListingState {
    pub fn new(id: u64, title: String, path: String) -> Self {
        Self {
            id,
            title,
            path,
            paged: PagedItems::default(),
        }
    }
}

pub fn page(
    state: &ListingState,
    posters: &PosterStore,
    narrow: bool,
    toolbar_h: f32,
    scroll_restore_gen: u64,
) -> Page<Message> {
    let page_id = state.id;
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);

    if state.paged.loading && state.paged.items.is_empty() {
        return Page::new(loading_view(tr!("loading")))
            .title(&state.title)
            .action(refresh)
            .key(("listing", state.id));
    }
    if let Some(error) = &state.paged.error {
        return Page::new(error_view(
            tr!("list-failed"),
            error,
            Message::RefreshActive,
        ))
        .title(&state.title)
        .action(refresh)
        .key(("listing", state.id));
    }
    if state.paged.items.is_empty() && state.paged.loaded_once {
        return Page::new(empty_state("folder-videos-symbolic", tr!("list-empty")))
            .title(&state.title)
            .action(refresh)
            .key(("listing", state.id));
    }

    let grid = poster_grid(
        &state.paged,
        posters.ready_paths(),
        narrow,
        toolbar_h,
        0.0,
        scroll_restore_gen,
        Message::OpenMedia,
        move |bounds| Message::ListingScroll { page_id, bounds },
    );

    Page::new(grid)
        .under_toolbar()
        .title(&state.title)
        .action(refresh)
        .key(("listing", state.id))
}
