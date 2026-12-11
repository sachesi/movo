use crate::i18n::tr;
use meridian_toolkit::{prelude::*, style::DIM};

pub fn loading_view<M: 'static>(title: impl Into<String>) -> View<M> {
    col![
        spinner()
            .min_size(32.0, 32.0)
            .align(Align::Center, Align::Center),
        label(title)
            .font(Font::HEADING)
            .opacity(DIM)
            .align(Align::Center, Align::Center),
    ]
    .spacing(12.0)
    .align(Align::Center, Align::Center)
    .expand()
    .into()
}

pub fn error_view<M: Clone + 'static>(
    title: impl Into<String>,
    message: impl Into<String>,
    retry: M,
) -> View<M> {
    empty_state("dialog-warning-symbolic", title)
        .description(message)
        .action(tr!("try-again"), retry)
        .margin(Insets::x(20.0))
        .into()
}

pub fn signed_out_view<M: Clone + 'static>(title: impl Into<String>, sign_in: M) -> View<M> {
    empty_state("avatar-default-symbolic", title)
        .description(tr!("account-not-signed-in-hint"))
        .action(tr!("account-sign-in"), sign_in)
        .margin(Insets::x(20.0))
        .into()
}
