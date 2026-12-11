use crate::i18n::tr;
use crate::message::{CountryPickerTarget, Message};
use crate::posters::PosterStore;
use crate::ui::cards::poster_grid;
use crate::ui::navigation::NARROW_BAR_CLEARANCE;
use crate::ui::states::{error_view, loading_view};
use crate::ui::{PAGE_MARGIN, catalog_category_label, catalog_sort_label, country_label_for_code};
use crate::views::PagedItems;
use meridian_toolkit::prelude::*;
use movo_core::client::models::CatalogCategory;

const CATEGORIES: [CatalogCategory; 5] = [
    CatalogCategory::All,
    CatalogCategory::Films,
    CatalogCategory::Series,
    CatalogCategory::Cartoons,
    CatalogCategory::Animation,
];

const SORTS: [&str; 4] = ["popular", "watching", "new", "last"];

#[derive(Debug)]
pub struct CatalogState {
    pub category: CatalogCategory,
    pub sort: &'static str,
    pub country: Option<String>,
    pub paged: PagedItems,
}

impl Default for CatalogState {
    fn default() -> Self {
        Self {
            category: CatalogCategory::All,
            sort: "popular",
            country: None,
            paged: PagedItems::default(),
        }
    }
}

pub fn page(state: &CatalogState, posters: &PosterStore, narrow: bool) -> Page<Message> {
    let title = tr!("nav-catalog");
    let refresh =
        icon_button("view-refresh-symbolic", tr!("refresh")).on_press(Message::RefreshActive);
    let bar = filter_bar(state);
    let clearance = if narrow { NARROW_BAR_CLEARANCE } else { 0.0 };

    let content: View<Message> = if state.paged.loading && state.paged.items.is_empty() {
        loading_view(tr!("catalog-loading"))
    } else if let Some(error) = &state.paged.error {
        error_view(tr!("catalog-failed"), error, Message::RefreshActive)
    } else if state.paged.items.is_empty() && state.paged.loaded_once {
        empty_state("folder-videos-symbolic", tr!("catalog-empty")).into()
    } else {
        poster_grid(
            &state.paged.cards,
            posters.ready_paths(),
            state.paged.loading_more,
            state.paged.can_load_more(),
            clearance,
            Message::OpenMedia,
            Message::CatalogScroll,
        )
    };

    Page::new(content).title(title).pinned(bar).action(refresh)
}

fn filter_bar(state: &CatalogState) -> View<Message> {
    let category_names: Vec<String> = CATEGORIES.into_iter().map(catalog_category_label).collect();
    let category_idx = CATEGORIES
        .iter()
        .position(|candidate| *candidate == state.category)
        .unwrap_or(0);
    let category_drop = dropdown(category_names, category_idx, |index| {
        Message::CatalogCategory(
            CATEGORIES
                .get(index)
                .copied()
                .unwrap_or(CatalogCategory::All),
        )
    })
    .accessible_name(tr!("catalog-category"));

    let sort_names: Vec<String> = SORTS.into_iter().map(catalog_sort_label).collect();
    let sort_idx = SORTS
        .iter()
        .position(|candidate| *candidate == state.sort)
        .unwrap_or(0);
    let sort_drop = dropdown(sort_names, sort_idx, |index| {
        Message::CatalogSort(SORTS.get(index).copied().unwrap_or("popular"))
    })
    .accessible_name(tr!("catalog-sort"));

    let country_text = match &state.country {
        Some(code) => format!(
            "{}: {}",
            tr!("catalog-country"),
            country_label_for_code(code)
        ),
        None => tr!("catalog-all-countries"),
    };
    let country_btn = button(country_text)
        .when(state.country.is_some(), Button::suggested)
        .on_press(Message::OpenCountryPicker(CountryPickerTarget::Catalog));
    let clear_country = state.country.as_ref().map(|_| {
        icon_button("edit-clear-symbolic", tr!("search-clear"))
            .flat()
            .on_press(Message::CatalogCountry(None))
    });

    wrap_box![category_drop, sort_drop, country_btn, ..clear_country]
        .spacing(8.0)
        .margin(Insets::xy(PAGE_MARGIN, 8.0))
        .into()
}
