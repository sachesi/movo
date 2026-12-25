use super::{
    AppPickerModal, CommentsModal, CountryPickerModal, FavoritesPickerModal, QualityPickerModal,
    RatingModal, SearchFiltersModal, SignInModal,
};
use crate::i18n::{country_name, tr};
use crate::message::Message;
use crate::playback::quality_labels;
use crate::ui::filtered_countries;
use crate::ui::states::{error_view, loading_view};
use crate::views::LoadState;
use meridian_toolkit::{paint, prelude::*, style::DIM};
use movo_core::client::models::Comment;

pub fn sign_in(modal: &SignInModal) -> View<Message> {
    let can_submit = !modal.busy && !modal.username.trim().is_empty() && !modal.password.is_empty();
    let user_row = entry_row(
        tr!("account-username"),
        entry(&modal.username)
            .on_input(Message::SignInUsername)
            .on_submit(Message::SubmitSignIn)
            .enabled(!modal.busy)
            .when(
                modal.error.is_none() && modal.username.is_empty(),
                Entry::autofocus,
            ),
    );
    let pass_row = entry_row(
        tr!("account-password"),
        password_entry(&modal.password)
            .revealable()
            .on_password_input(Message::SignInPassword)
            .on_submit(Message::SubmitSignIn)
            .enabled(!modal.busy)
            .key("signin-password"),
    );
    let error = modal.error.as_ref().map(|message| {
        label(message)
            .font(Font::SMALL)
            .color(paint::ERROR_TEXT)
            .wrap()
            .align(Align::Start, Align::Center)
    });
    let busy = modal.busy.then(|| {
        spinner()
            .min_size(20.0, 20.0)
            .align(Align::Center, Align::Center)
    });

    let body = col![
        label(tr!("account-sign-in-desc"))
            .opacity(DIM)
            .wrap()
            .align(Align::Start, Align::Start),
        card_list([View::from(user_row), View::from(pass_row)]),
        ..error,
        ..busy,
    ]
    .spacing(12.0)
    .margin(Insets::xy(24.0, 16.0));

    form_dialog(tr!("account-sign-in-title"), body)
        .width(500.0)
        .cancel(tr!("cancel"), Message::CloseModal)
        .confirm(
            tr!("account-sign-in"),
            can_submit.then_some(Message::SubmitSignIn),
        )
        .into()
}

pub fn sign_out_confirm() -> View<Message> {
    alert(tr!("account-sign-out-title"))
        .body(tr!("account-sign-out-body"))
        .answer(tr!("cancel"), Answer::Plain, Message::CloseModal)
        .answer(
            tr!("account-sign-out"),
            Answer::Destructive,
            Message::ConfirmSignOut,
        )
        .escape(Message::CloseModal)
        .into()
}

pub fn session_only_notice() -> View<Message> {
    alert(tr!("account-session-only-title"))
        .body(tr!("account-session-only-body"))
        .answer(tr!("done"), Answer::Suggested, Message::CloseModal)
        .escape(Message::CloseModal)
        .into()
}

pub fn remove_history_confirm(id: &str, title: &str) -> View<Message> {
    alert(tr!("history-remove-title"))
        .body(format!("{title}\n\n{}", tr!("history-remove-body")))
        .answer(tr!("cancel"), Answer::Plain, Message::CloseModal)
        .answer(
            tr!("history-remove"),
            Answer::Destructive,
            Message::HistoryConfirmRemove(id.to_owned()),
        )
        .escape(Message::CloseModal)
        .into()
}

pub fn rating(modal: &RatingModal) -> View<Message> {
    let control = spin_row(
        tr!("rating-label"),
        modal.value,
        Steps::new(1.0, 10.0, 1.0),
        Message::RatingValue,
    );
    let body = col![
        label(tr!("rating-body"))
            .opacity(DIM)
            .wrap()
            .align(Align::Start, Align::Start),
        card_list([control]),
    ]
    .spacing(12.0)
    .margin(Insets::xy(24.0, 16.0));

    form_dialog(tr!("rating-title"), body)
        .width(420.0)
        .cancel(tr!("cancel"), Message::CloseModal)
        .confirm(
            tr!("details-rate"),
            (!modal.busy).then_some(Message::RatingSubmit),
        )
        .into()
}

pub fn favorites_picker(modal: &FavoritesPickerModal) -> View<Message> {
    let page_id = modal.page_id;
    let body: View<Message> = if modal.categories.is_empty() {
        empty_state("starred-symbolic", tr!("favorites-empty-folders"))
            .min_size(0.0, 180.0)
            .into()
    } else {
        let rows = modal
            .categories
            .iter()
            .filter_map(|category| {
                let id = category.id?;
                let active = modal.active_ids.contains(&id);
                let mut row = list_row(&category.name)
                    .prefix(check(active))
                    .on_press(Message::DetailsToggleFavorite {
                        page_id,
                        category_id: id,
                    })
                    .key(id);
                if category.count > 0 {
                    row = row.subtitle(tr!("titles-count", count = category.count));
                }
                Some(row)
            })
            .collect::<Vec<_>>();
        card_list(rows).margin(Insets::xy(20.0, 12.0)).into()
    };

    dialog(tr!("details-favorites-group"), Message::CloseModal, body)
        .width(420.0)
        .max_height(460.0)
        .dismiss_on_scrim()
        .into()
}

pub fn quality_picker(modal: &QualityPickerModal) -> View<Message> {
    let labels = quality_labels(&modal.bundle);
    let rows = labels.into_iter().enumerate().map(|(index, label_text)| {
        list_row(label_text)
            .prefix(radio(index == modal.selected))
            .on_press(Message::QualityPickerSelect(index))
            .key(index)
    });
    let body = card_list(rows).margin(Insets::xy(20.0, 12.0));
    form_dialog(tr!("play-choose-quality"), body)
        .width(400.0)
        .max_height(420.0)
        .cancel(tr!("cancel"), Message::CloseModal)
        .confirm(tr!("details-watch"), Some(Message::QualityPickerConfirm))
        .into()
}

pub fn app_picker(modal: &AppPickerModal) -> View<Message> {
    let body: View<Message> = if modal.apps.is_empty() {
        empty_state("dialog-information-symbolic", tr!("play-no-app-title"))
            .description(tr!("play-no-app-body"))
            .min_size(0.0, 200.0)
            .into()
    } else {
        let rows = modal.apps.iter().map(|app| {
            let leading: View<Message> = match &app.icon {
                Some(icon_ref) => desktop_icon(icon_ref, 24.0),
                None => icon("application-x-executable-symbolic", 24.0).into(),
            };
            list_row(&app.name)
                .prefix(leading)
                .on_press(Message::AppPickerSelect(app.app_id.clone()))
                .key(app.app_id.clone())
        });
        card_list(rows).margin(Insets::xy(20.0, 12.0)).into()
    };

    dialog(tr!("play-choose-app"), Message::CloseModal, body)
        .width(420.0)
        .max_height(460.0)
        .dismiss_on_scrim()
        .into()
}

pub fn country_picker(modal: &CountryPickerModal) -> View<Message> {
    let search = search_entry(
        &modal.query,
        tr!("settings-country-search"),
        Message::CountryPickerQuery,
    )
    .autofocus()
    .expand_width();

    let matches = filtered_countries(&modal.query);
    let mut rows: Vec<View<Message>> = Vec::with_capacity(matches.len() + 1);
    if modal.query.trim().is_empty() {
        rows.push(
            list_row(tr!("catalog-all-countries"))
                .prefix(radio(modal.selected.is_none()))
                .on_press(Message::CountryPickerPick(None))
                .key("all")
                .into(),
        );
    }
    for entry in matches {
        let chosen = modal.selected.as_deref() == Some(entry.code);
        rows.push(
            list_row(country_name(&entry))
                .prefix(radio(chosen))
                .on_press(Message::CountryPickerPick(Some(entry.code.to_owned())))
                .key(entry.code)
                .into(),
        );
    }

    let list_view: View<Message> = if rows.is_empty() {
        empty_state("edit-find-symbolic", tr!("list-empty"))
            .min_size(0.0, 180.0)
            .into()
    } else {
        card_list(rows).into()
    };

    let body = col![search, list_view]
        .spacing(12.0)
        .margin(Insets::xy(20.0, 12.0));

    dialog(tr!("catalog-country"), Message::CloseModal, body)
        .width(460.0)
        .max_height(520.0)
        .dismiss_on_scrim()
        .into()
}

pub fn search_filters(modal: &SearchFiltersModal) -> View<Message> {
    let title = tr!("search-advanced");
    match &modal.data {
        LoadState::Idle | LoadState::Loading => dialog(
            title,
            Message::CloseModal,
            loading_view(tr!("loading")).min_size(0.0, 200.0),
        )
        .width(460.0)
        .into(),
        LoadState::Error(message) => dialog(
            title.clone(),
            Message::CloseModal,
            error_view(title, message, Message::OpenSearchFilters).min_size(0.0, 220.0),
        )
        .width(460.0)
        .into(),
        LoadState::Ready(filters) if filters.is_empty() => dialog(
            title,
            Message::CloseModal,
            empty_state("edit-find-symbolic", tr!("list-empty")).min_size(0.0, 180.0),
        )
        .width(460.0)
        .into(),
        LoadState::Ready(filters) => search_filters_form(modal, filters, title),
    }
}

fn search_filters_form(
    modal: &SearchFiltersModal,
    filters: &[movo_core::client::models::SearchFilter],
    title: String,
) -> View<Message> {
    let cat_idx = modal.category_idx.min(filters.len().saturating_sub(1));
    let active = &filters[cat_idx];
    let categories: Vec<String> = filters.iter().map(|f| f.name.clone()).collect();
    let mut genres = vec![tr!("search-any")];
    genres.extend(active.genres.iter().map(|g| g.name.clone()));
    let mut years = vec![tr!("search-any")];
    years.extend(active.years.iter().map(|y| y.name.clone()));

    let rows: Vec<View<Message>> = vec![
        combo_row(
            tr!("catalog-category"),
            categories,
            cat_idx,
            Message::SearchFilterCategory,
        )
        .into(),
        combo_row(
            tr!("search-genre"),
            genres,
            modal.genre_idx.min(active.genres.len()),
            Message::SearchFilterGenre,
        )
        .into(),
        combo_row(
            tr!("search-year"),
            years,
            modal.year_idx.min(active.years.len()),
            Message::SearchFilterYear,
        )
        .into(),
    ];
    form_dialog(title, card_list(rows).margin(Insets::xy(20.0, 12.0)))
        .width(460.0)
        .cancel(tr!("cancel"), Message::CloseModal)
        .confirm(tr!("search-browse"), Some(Message::ApplySearchFilters))
        .into()
}

pub fn comments(modal: &CommentsModal) -> View<Message> {
    let content: View<Message> = match &modal.data {
        LoadState::Idle | LoadState::Loading => loading_view(tr!("loading")).min_size(0.0, 260.0),
        LoadState::Error(message) => error_view(
            tr!("comments-title"),
            message,
            Message::CommentsPage(modal.page),
        )
        .min_size(0.0, 260.0),
        LoadState::Ready(page_data) if page_data.items.is_empty() => {
            empty_state("mail-unread-symbolic", tr!("comments-empty"))
                .min_size(0.0, 220.0)
                .into()
        }
        LoadState::Ready(page_data) => comments_body(modal, &page_data.items),
    };

    dialog(tr!("comments-title"), Message::CloseModal, content)
        .width(620.0)
        .max_height(560.0)
        .dismiss_on_scrim()
        .into()
}

fn comments_body(modal: &CommentsModal, items: &[Comment]) -> View<Message> {
    let cards = items
        .iter()
        .map(|comment| comment_card(comment, modal.revealed_spoilers.contains(&comment.id)));
    let pager = row![
        button(tr!("comments-previous"))
            .enabled(modal.page > 1)
            .on_press(Message::CommentsPage(modal.page.saturating_sub(1).max(1))),
        label(tr!(
            "comments-page",
            page = modal.page,
            total = modal.total_pages.max(1)
        ))
        .font(Font::SMALL)
        .opacity(DIM)
        .align(Align::Center, Align::Center)
        .expand_width(),
        button(tr!("comments-next"))
            .enabled(modal.page < modal.total_pages)
            .on_press(Message::CommentsPage(
                (modal.page + 1).min(modal.total_pages.max(1)),
            )),
    ]
    .spacing(12.0)
    .align(Align::Fill, Align::Center)
    .margin(Insets::default().top(8.0));

    col![column(cards).spacing(10.0), pager]
        .spacing(12.0)
        .margin(Insets::xy(20.0, 12.0))
        .into()
}

fn comment_card(comment: &Comment, revealed: bool) -> View<Message> {
    let indent = (comment.indent.min(4) as f32) * 18.0;
    let header = row![
        label(&comment.username)
            .font(Font::HEADING)
            .align(Align::Start, Align::Center)
            .expand_width(),
        label(&comment.date)
            .font(Font::SMALL)
            .opacity(DIM)
            .align(Align::End, Align::Center),
    ]
    .spacing(8.0);

    let body: View<Message> = if comment.has_spoiler && !revealed {
        button(tr!("comments-show-spoiler"))
            .small()
            .on_press(Message::CommentsRevealSpoiler(comment.id.clone()))
            .align(Align::Start, Align::Center)
            .into()
    } else {
        label(&comment.text)
            .wrap()
            .selectable()
            .align(Align::Start, Align::Start)
            .into()
    };

    let like_text = if comment.likes != 0 {
        format!("{} ({})", tr!("comments-like"), comment.likes)
    } else {
        tr!("comments-like")
    };
    let like_btn = button(like_text)
        .small()
        .flat()
        .active(comment.is_liked)
        .on_press(Message::CommentsLike(comment.id.clone()))
        .align(Align::Start, Align::Center);

    col![header, body, like_btn]
        .spacing(8.0)
        .padding(Insets::all(12.0))
        .background(paint::CARD)
        .border(1.0, paint::CARD_RIM)
        .radius(12.0)
        .margin(Insets::default().left(indent))
        .key(comment.id.clone())
        .into()
}
