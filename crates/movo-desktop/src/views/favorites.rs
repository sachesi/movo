use crate::i18n::tr;
use crate::message::Message;
use crate::posters::PosterStore;
use crate::ui::PAGE_MARGIN;
use crate::ui::cards::{GRID_HEADER_MAX_WIDTH, poster_grid};
use crate::ui::states::{error_view, loading_view, signed_out_view};
use crate::views::PagedItems;
use meridian_toolkit::prelude::*;
use movo_core::client::models::FavoritesCollection;

#[derive(Debug, Default)]
pub struct FavoritesState {
    pub categories: Vec<FavoritesCollection>,
    pub selected: Option<i64>,
    pub loading_categories: bool,
    pub categories_error: Option<String>,
    pub paged: PagedItems,
}

impl FavoritesState {
    pub fn clear(&mut self) {
        self.categories.clear();
        self.selected = None;
        self.loading_categories = false;
        self.categories_error = None;
        self.paged.reset_idle();
    }
}

pub fn page(
    state: &FavoritesState,
    signed_in: bool,
    posters: &PosterStore,
    narrow: bool,
    toolbar_h: f32,
    bottom_clearance: f32,
    scroll_restore_gen: u64,
) -> Page<Message> {
    let title = tr!("nav-favorites");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);

    if !signed_in {
        return Page::new(signed_out_view(
            tr!("favorites-sign-in"),
            Message::OpenSignIn,
        ))
        .title(title);
    }

    let selector = (state.categories.len() > 1).then(|| {
        let labels: Vec<String> = state.categories.iter().map(category_label).collect();
        let chosen = state
            .categories
            .iter()
            .position(|cat| cat.id == state.selected)
            .unwrap_or(0);
        let margin_x = if narrow { 16.0 } else { PAGE_MARGIN };
        row![
            dropdown(labels, chosen, Message::FavoritesCategory)
                .accessible_name(tr!("favorites-collection"))
        ]
        .clamp(GRID_HEADER_MAX_WIDTH, GRID_HEADER_MAX_WIDTH)
        .margin(Insets::xy(margin_x, 8.0))
    });

    let non_grid: Option<View<Message>> =
        if state.loading_categories || (state.paged.loading && state.paged.items.is_empty()) {
            Some(loading_view(tr!("favorites-loading")))
        } else if let Some(error) = state
            .categories_error
            .as_ref()
            .or(state.paged.error.as_ref())
        {
            Some(error_view(
                tr!("favorites-failed"),
                error,
                Message::RefreshActive,
            ))
        } else if state.paged.items.is_empty() && state.paged.loaded_once {
            Some(empty_state("starred-symbolic", tr!("favorites-empty")).into())
        } else {
            None
        };

    if let Some(content) = non_grid {
        return Page::new(content)
            .title(title)
            .when_some(selector, Page::pinned)
            .action(refresh);
    }

    if let Some(bar) = selector {
        let grid = poster_grid(
            &state.paged,
            posters.ready_paths(),
            narrow,
            0.0,
            0.0,
            scroll_restore_gen,
            Message::OpenMedia,
            Message::FavoritesScroll,
        );
        return Page::new(grid).title(title).pinned(bar).action(refresh);
    }

    let grid = poster_grid(
        &state.paged,
        posters.ready_paths(),
        narrow,
        toolbar_h,
        bottom_clearance,
        scroll_restore_gen,
        Message::OpenMedia,
        Message::FavoritesScroll,
    );
    Page::new(grid).under_toolbar().title(title).action(refresh)
}

fn category_label(category: &FavoritesCollection) -> String {
    if category.count > 0 {
        format!("{} ({})", category.name, category.count)
    } else {
        category.name.clone()
    }
}
