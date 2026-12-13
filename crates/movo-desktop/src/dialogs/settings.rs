use super::SettingsModal;
use crate::i18n::{country_name, tr};
use crate::message::{Area, Message};
use crate::playback::{PLAYERS, QUALITIES, on_path};
use crate::posters::PosterStore;
use crate::ui::{area_title, filtered_countries, hidden_countries_summary};
use meridian_toolkit::{paint, prelude::*, style::DIM};
use movo_core::client::models::UserProfile;
use movo_core::storage::settings::AppSettings;

pub fn dialog(
    modal: &SettingsModal,
    settings: &AppSettings,
    user: Option<&UserProfile>,
    posters: &PosterStore,
) -> View<Message> {
    let mut dlg = settings_dialog(tr!("settings-title"), Message::CloseModal)
        .search(modal.search.clone(), Message::SettingsSearch)
        .page(
            tr!("settings-tab-general"),
            [account_section(user, posters), appearance_section(settings)],
        )
        .page(
            tr!("settings-tab-playback"),
            [playback_section(modal, settings)],
        )
        .page(
            tr!("settings-tab-listings"),
            [
                listings_section(settings),
                cache_section(modal.cache_cleared),
            ],
        );

    if modal.hidden_countries_open {
        dlg = dlg.subpage(
            tr!("settings-hidden-countries"),
            Message::SettingsCloseHiddenCountries,
            hidden_countries_subpage(modal, settings),
        );
    }

    dlg.into()
}

fn account_section(user: Option<&UserProfile>, posters: &PosterStore) -> Section<Message> {
    let row = match user {
        Some(profile) => {
            let status = if let Some(days) = profile.premium_days {
                tr!("account-premium-days", days = days)
            } else if profile.is_vip {
                tr!("account-vip")
            } else {
                tr!("account-standard")
            };
            let mut pic = avatar(&profile.username, 36.0);
            if let Some(path) = profile
                .avatar_url
                .as_deref()
                .and_then(|url| posters.path(url))
            {
                pic = pic.picture(path);
            }
            list_row(&profile.username)
                .subtitle(status)
                .prefix(pic)
                .suffix(
                    button(tr!("account-sign-out"))
                        .destructive()
                        .on_press(Message::RequestSignOut),
                )
        }
        None => list_row(tr!("account-not-signed-in"))
            .subtitle(tr!("account-sign-in-row-hint"))
            .prefix(icon("avatar-default-symbolic", 24.0).opacity(DIM))
            .suffix(
                button(tr!("account-sign-in"))
                    .suggested()
                    .on_press(Message::OpenSignIn),
            ),
    };

    let mut sec = section(tr!("account-hdrezka"));
    if user.is_none() {
        sec = sec.description(tr!("account-hdrezka-desc"));
    }
    sec.rows([row])
}

fn appearance_section(settings: &AppSettings) -> Section<Message> {
    let theme_choices = [
        tr!("settings-theme-system"),
        tr!("settings-theme-light"),
        tr!("settings-theme-dark"),
    ];
    let theme_idx = match settings.theme.as_str() {
        "light" => 1,
        "dark" => 2,
        _ => 0,
    };
    let theme_row = combo_row(
        tr!("settings-theme"),
        theme_choices,
        theme_idx,
        Message::SettingsTheme,
    );

    let area_names: Vec<String> = Area::ALL.into_iter().map(area_title).collect();
    let area_idx = Area::ALL
        .iter()
        .position(|area| area.as_setting() == settings.initial_view)
        .unwrap_or(0);
    let initial_row = combo_row(
        tr!("settings-initial-screen"),
        area_names,
        area_idx,
        Message::SettingsInitialView,
    );

    section(tr!("settings-appearance")).rows([View::from(theme_row), View::from(initial_row)])
}

fn playback_section(modal: &SettingsModal, settings: &AppSettings) -> Section<Message> {
    let quality_idx = QUALITIES
        .iter()
        .position(|value| *value == settings.default_quality)
        .unwrap_or(3);
    let mut rows: Vec<View<Message>> = vec![
        combo_row(
            tr!("settings-default-quality"),
            QUALITIES,
            quality_idx,
            Message::SettingsDefaultQuality,
        )
        .into(),
        switch_row(
            tr!("settings-ask-quality"),
            settings.ask_quality_before_play,
            Message::SettingsToggleAskQuality,
        )
        .subtitle(tr!("settings-ask-quality-hint"))
        .into(),
        switch_row(
            tr!("settings-auto-next"),
            settings.auto_next_episode,
            Message::SettingsToggleAutoNext,
        )
        .subtitle(tr!("settings-auto-next-hint"))
        .into(),
        switch_row(
            tr!("settings-sort-voices"),
            settings.sort_voices,
            Message::SettingsToggleSortVoices,
        )
        .subtitle(tr!("settings-sort-voices-hint"))
        .into(),
    ];
    rows.extend(player_picker_rows(modal, settings));

    section(tr!("details-playback"))
        .description(tr!("settings-playback-desc"))
        .rows(rows)
}

fn player_picker_rows(modal: &SettingsModal, settings: &AppSettings) -> Vec<View<Message>> {
    let stored = settings.external_player.trim();
    let player_idx = if modal.player_custom_mode {
        PLAYERS.len() - 1
    } else {
        PLAYERS
            .iter()
            .position(|candidate| !candidate.is_empty() && *candidate == stored)
            .unwrap_or(PLAYERS.len() - 1)
    };
    let player_names = [
        tr!("settings-player-builtin"),
        tr!("settings-player-mpv"),
        tr!("settings-player-vlc"),
        tr!("settings-player-ask"),
        tr!("settings-player-default"),
        tr!("settings-player-custom"),
    ];
    let mut rows: Vec<View<Message>> = vec![
        combo_row(
            tr!("settings-player"),
            player_names,
            player_idx,
            Message::SettingsPlayer,
        )
        .subtitle(player_hint(stored))
        .into(),
    ];
    if player_idx == PLAYERS.len() - 1 {
        rows.push(
            entry_row(
                tr!("settings-player-command"),
                entry(&settings.external_player).on_input(Message::SettingsCustomCommand),
            )
            .into(),
        );
    }
    rows
}

fn player_hint(command: &str) -> String {
    if command == "builtin" {
        return tr!("settings-player-builtin-hint");
    }
    let handled_by_desktop = matches!(command, "" | "default" | "ask");
    if !handled_by_desktop && !on_path(command) {
        tr!("settings-player-missing", command = command)
    } else if command == "ask" {
        tr!("settings-player-ask-hint")
    } else if handled_by_desktop {
        tr!("settings-player-default-hint")
    } else {
        tr!("settings-player-mpv-hint")
    }
}

fn listings_section(settings: &AppSettings) -> Section<Message> {
    let hidden_row = list_row(tr!("settings-hidden-countries"))
        .subtitle(hidden_countries_summary(&settings.hidden_countries))
        .suffix(icon("go-next-symbolic", 16.0).opacity(DIM))
        .on_press(Message::SettingsOpenHiddenCountries);

    section(tr!("settings-listings"))
        .description(tr!("settings-listings-desc"))
        .rows([hidden_row])
}

fn cache_section(cleared: bool) -> Section<Message> {
    let action = if cleared {
        button(tr!("settings-cleared")).enabled(false)
    } else {
        button(tr!("search-clear"))
            .destructive()
            .on_press(Message::SettingsClearCache)
    };
    let clear_row = list_row(tr!("settings-clear-cache"))
        .subtitle(tr!("settings-clear-cache-hint"))
        .suffix(action);
    section(tr!("settings-cache")).rows([clear_row])
}

fn hidden_countries_subpage(modal: &SettingsModal, settings: &AppSettings) -> View<Message> {
    let search = search_entry(
        &modal.hidden_query,
        tr!("settings-country-search"),
        Message::SettingsHiddenQuery,
    )
    .autofocus()
    .expand_width();

    let clear_btn = (!settings.hidden_countries.is_empty()).then(|| {
        button(tr!("settings-country-clear"))
            .flat()
            .foreground(paint::DESTRUCTIVE_TEXT)
            .on_press(Message::SettingsClearHiddenCountries)
    });

    let matches = filtered_countries(&modal.hidden_query);
    let list_view: View<Message> = if matches.is_empty() {
        empty_state("edit-find-symbolic", tr!("list-empty"))
            .min_size(0.0, 200.0)
            .into()
    } else {
        let rows = matches.into_iter().map(|entry| {
            let selected = settings
                .hidden_countries
                .iter()
                .any(|code| code == entry.code);
            list_row(country_name(&entry))
                .prefix(check(selected))
                .on_press(Message::SettingsToggleHiddenCountry(entry.code.to_owned()))
                .key(entry.code)
        });
        card_list(rows).into()
    };

    col![
        row![search, ..clear_btn]
            .spacing(8.0)
            .align(Align::Fill, Align::Center),
        list_view,
    ]
    .spacing(12.0)
    .margin(Insets::xy(24.0, 12.0))
    .into()
}
