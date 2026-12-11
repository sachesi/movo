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

pub fn page(state: &ListingState, posters: &PosterStore) -> Page<Message> {
    let page_id = state.id;
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);

    let content: View<Message> = if state.paged.loading && state.paged.items.is_empty() {
        loading_view(tr!("loading"))
    } else if let Some(error) = &state.paged.error {
        error_view(tr!("list-failed"), error, Message::RefreshActive)
    } else if state.paged.items.is_empty() && state.paged.loaded_once {
        empty_state("folder-videos-symbolic", tr!("list-empty")).into()
    } else {
        poster_grid(
            &state.paged.cards,
            posters.ready_paths(),
            state.paged.loading_more,
            state.paged.can_load_more(),
            0.0,
            Message::OpenMedia,
            move |bounds| Message::ListingScroll { page_id, bounds },
        )
    };

    Page::new(content)
        .title(&state.title)
        .action(refresh)
        .key(("listing", state.id))
}
