use crate::i18n::tr;
use crate::message::{CountryPickerTarget, Message};
use crate::posters::PosterStore;
use crate::ui::cards::poster_grid;
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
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

pub fn page(state: &SearchState, posters: &PosterStore, narrow: bool) -> Page<Message> {
    let title = tr!("nav-search");
    let pinned = search_header(state, narrow);
    let clearance = if narrow { NARROW_BAR_CLEARANCE } else { 0.0 };

    let content: View<Message> = if state.submitted_query.is_empty() {
        idle_body(state, clearance)
    } else if state.paged.loading && state.paged.items.is_empty() {
        loading_view(tr!("search-loading"))
    } else if let Some(error) = &state.paged.error {
        error_view(tr!("search-failed"), error, Message::SearchSubmit)
    } else if state.paged.items.is_empty() && state.paged.loaded_once {
        empty_state("system-search-symbolic", tr!("search-empty"))
            .description(tr!("search-empty-hint"))
            .margin(Insets::x(20.0))
            .into()
    } else {
        poster_grid(
            &state.paged,
            posters.ready_paths(),
            narrow,
            clearance,
            Message::OpenMedia,
            Message::SearchScroll,
        )
    };

    Page::new(content).title(title).pinned(pinned)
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
        .margin(Insets::xy(margin_x, 8.0))
        .into()
}

fn idle_body(state: &SearchState, clearance: f32) -> View<Message> {
    let prompt = empty_state("system-search-symbolic", tr!("search-prompt"))
        .description(tr!("search-prompt-hint"))
        .margin(Insets::x(20.0));
    if state.recent.is_empty() {
        return prompt.into();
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

    scroll(
        Axis::Down,
        col![sections([recent]), prompt]
            .spacing(16.0)
            .margin(Insets::default().bottom(clearance)),
    )
    .expand()
    .into()
}
