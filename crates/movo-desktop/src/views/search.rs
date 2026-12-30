use crate::i18n::tr;
use crate::message::{CountryPickerTarget, Message};
use crate::posters::PosterStore;
use crate::ui::cards::{GRID_HEADER_MAX_WIDTH, poster_grid_scroll};
use crate::ui::states::{error_view, loading_view};
use crate::ui::{CONTENT_MAX_WIDTH, PAGE_MARGIN};
use crate::views::PagedItems;
use meridian_toolkit::prelude::*;

#[derive(Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub submitted_query: String,
    pub query_id: u64,
    pub suggestions: Vec<String>,
    pub recent: Vec<String>,
    pub paged: PagedItems,
}

pub fn page(
    state: &SearchState,
    posters: &PosterStore,
    narrow: bool,
    toolbar_h: f32,
    bottom_clearance: f32,
    scroll_restore_gen: u64,
) -> Page<Message> {
    let title = tr!("nav-search");
    let pinned = search_header(state, narrow);

    if state.submitted_query.is_empty() {
        return idle_page(state, title, pinned, toolbar_h, bottom_clearance);
    }
    if state.paged.loading && state.paged.items.is_empty() {
        return Page::new(loading_view(tr!("search-loading")))
            .title(title)
            .pinned(pinned);
    }
    if let Some(error) = &state.paged.error {
        return Page::new(error_view(
            tr!("search-failed"),
            error,
            Message::SearchSubmit,
        ))
        .title(title)
        .pinned(pinned);
    }
    if state.paged.items.is_empty() && state.paged.loaded_once {
        return Page::new(
            empty_state("system-search-symbolic", tr!("search-empty"))
                .description(tr!("search-empty-hint")),
        )
        .title(title)
        .pinned(pinned);
    }

    let grid = poster_grid_scroll(
        &state.paged,
        posters.ready_paths(),
        narrow,
        toolbar_h,
        bottom_clearance,
        scroll_restore_gen,
        Message::OpenMedia,
        Message::SearchScroll,
    )
    .pinned_header(pinned)
    .expand()
    .key("poster-grid-scroll");

    Page::new(grid).under_toolbar().title(title)
}

fn search_header(state: &SearchState, narrow: bool) -> View<Message> {
    let field = search_entry(
        &state.query,
        tr!("search-placeholder"),
        Message::SearchQueryChanged,
    )
    .on_submit(Message::SearchSubmit)
    .expand_width()
    .key("search-input");

    let filters_btn = button(tr!("search-filters")).on_press(Message::OpenSearchFilters);
    let country_btn = button(tr!("catalog-country"))
        .on_press(Message::OpenCountryPicker(CountryPickerTarget::Search));

    let suggestions =
        (!state.suggestions.is_empty() && state.submitted_query != state.query.trim()).then(|| {
            let rows = state.suggestions.iter().take(6).map(|term| {
                list_row(term)
                    .ellipsize()
                    .on_press(Message::SearchPickQuery(term.clone()))
                    .key(term.clone())
            });
            card_list(rows)
                .margin(Insets::default().top(6.0))
                .max_width(CONTENT_MAX_WIDTH)
        });

    let controls: View<Message> = if narrow {
        col![field, row![filters_btn, country_btn].spacing(8.0)]
            .spacing(8.0)
            .into()
    } else {
        row![field, filters_btn, country_btn]
            .spacing(8.0)
            .align(Align::Fill, Align::Center)
            .into()
    };
    let margin_x = if narrow { 16.0 } else { PAGE_MARGIN };

    col![controls, ..suggestions]
        .clamp(GRID_HEADER_MAX_WIDTH, GRID_HEADER_MAX_WIDTH)
        .margin(Insets::xy(margin_x, 8.0))
        .into()
}

fn idle_page(
    state: &SearchState,
    title: String,
    pinned: View<Message>,
    toolbar_h: f32,
    bottom_clearance: f32,
) -> Page<Message> {
    let prompt = empty_state("system-search-symbolic", tr!("search-prompt"))
        .description(tr!("search-prompt-hint"));
    if state.recent.is_empty() {
        return Page::new(prompt).title(title).pinned(pinned);
    }
    let chips = state.recent.iter().map(|term| {
        button(term.clone())
            .on_press(Message::SearchPickQuery(term.clone()))
            .key(term.clone())
    });
    let recent = section(tr!("search-recent"))
        .suffix(
            button(tr!("search-clear"))
                .flat()
                .on_press(Message::SearchClearRecent),
        )
        .content(wrap_box(chips).spacing(8.0));

    let scroller = scroll(Axis::Down, col![sections([recent]), prompt].spacing(16.0))
        .scroll_insets(toolbar_h, bottom_clearance)
        .pinned_header(pinned)
        .expand()
        .key("search-idle-scroll");
    Page::new(scroller).under_toolbar().title(title)
}
