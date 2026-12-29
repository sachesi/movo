use super::MovoApp;
use crate::dialogs::{Modal, SettingsModal, SignInModal};
use crate::error::AuthError;
use crate::i18n::tr;
use crate::message::{Area, Message};
use crate::playback::{PLAYERS, QUALITIES};
use crate::runtime;
use movo_core::client::models::UserProfile;
use movo_core::storage::cache::ImageCache;
use std::sync::Arc;

impl MovoApp {
    pub(super) fn start_session_restore(&self) {
        let client = Arc::clone(&self.client);
        let remote = self.remote.clone();
        runtime::spawn_async(
            remote,
            async move {
                let joined = tokio::spawn(async move {
                    client.check_stream_hosts();
                    client
                        .restore_session()
                        .await
                        .map(|user| user.map(|profile| profile.username))
                        .map_err(AuthError::from)
                })
                .await;
                joined.unwrap_or(Err(AuthError::RestoreStopped))
            },
            Message::SessionRestored,
        );
    }

    pub(super) fn handle_settings(&mut self, message: Message) {
        match message {
            Message::SessionRestored(_)
            | Message::OpenSettings
            | Message::CloseModal
            | Message::OpenSignIn
            | Message::SignInUsername(_)
            | Message::SignInPassword(_)
            | Message::SubmitSignIn
            | Message::SignInFinished(_)
            | Message::RequestSignOut
            | Message::ConfirmSignOut
            | Message::SignOutFinished(_) => self.handle_auth(message),
            _ => self.handle_preferences(message),
        }
    }

    fn handle_auth(&mut self, message: Message) {
        match message {
            Message::SessionRestored(result) => self.on_session_restored(result),
            Message::OpenSettings => {
                self.modal = Some(Modal::Settings(SettingsModal::default()));
            }
            Message::CloseModal => self.close_modal(),
            Message::OpenSignIn => {
                let return_to_settings = matches!(self.modal, Some(Modal::Settings(_)));
                self.modal = Some(Modal::SignIn(SignInModal {
                    return_to_settings,
                    ..SignInModal::default()
                }));
            }
            Message::SignInUsername(name) => {
                if let Some(Modal::SignIn(state)) = &mut self.modal {
                    state.username = name;
                    state.error = None;
                }
            }
            Message::SignInPassword(secret) => {
                if let Some(Modal::SignIn(state)) = &mut self.modal {
                    state.password = secret;
                    state.error = None;
                }
            }
            Message::SubmitSignIn => self.submit_sign_in(),
            Message::SignInFinished(result) => self.on_sign_in_finished(result),
            Message::RequestSignOut => self.modal = Some(Modal::SignOutConfirm),
            Message::ConfirmSignOut => self.confirm_sign_out(),
            Message::SignOutFinished(result) => self.on_sign_out_finished(result),
            _ => {}
        }
    }

    fn handle_preferences(&mut self, message: Message) {
        match message {
            Message::SettingsSearch(query) => {
                if let Some(Modal::Settings(state)) = &mut self.modal {
                    state.search = query;
                }
            }
            Message::SettingsTheme(idx) => {
                self.settings.theme = ["system", "light", "dark"]
                    .get(idx)
                    .copied()
                    .unwrap_or("system")
                    .to_owned();
                self.persist_settings();
            }
            Message::SettingsInitialView(idx) => {
                let area = Area::ALL.get(idx).copied().unwrap_or(Area::Home);
                self.settings.initial_view = area.as_setting().to_owned();
                self.persist_settings();
            }
            Message::SettingsDefaultQuality(idx) => {
                self.settings.default_quality =
                    QUALITIES.get(idx).copied().unwrap_or("1080p").to_owned();
                self.persist_settings();
            }
            Message::SettingsToggleAskQuality => {
                self.settings.ask_quality_before_play = !self.settings.ask_quality_before_play;
                self.persist_settings();
            }
            Message::SettingsToggleAutoNext => {
                self.settings.auto_next_episode = !self.settings.auto_next_episode;
                self.persist_settings();
            }
            Message::SettingsToggleSortVoices => {
                self.settings.sort_voices = !self.settings.sort_voices;
                self.persist_settings();
            }
            Message::SettingsPlayer(idx) => self.select_player_preset(idx),
            Message::SettingsCustomCommand(command) => {
                self.settings.external_player = command;
                self.persist_settings();
            }
            Message::SettingsOpenHiddenCountries
            | Message::SettingsCloseHiddenCountries
            | Message::SettingsHiddenQuery(_)
            | Message::SettingsToggleHiddenCountry(_)
            | Message::SettingsClearHiddenCountries
            | Message::SettingsClearCache
            | Message::SettingsCacheCleared => self.handle_listings_settings(message),
            _ => {}
        }
    }

    fn select_player_preset(&mut self, idx: usize) {
        let chosen = PLAYERS.get(idx).copied().unwrap_or("");
        let is_custom = chosen.is_empty();
        if let Some(Modal::Settings(state)) = &mut self.modal {
            state.player_custom_mode = is_custom;
        }
        if !is_custom {
            self.settings.external_player = chosen.to_owned();
            self.persist_settings();
        }
    }

    fn handle_listings_settings(&mut self, message: Message) {
        match message {
            Message::SettingsOpenHiddenCountries => {
                if let Some(Modal::Settings(state)) = &mut self.modal {
                    state.hidden_countries_open = true;
                    state.hidden_query.clear();
                }
            }
            Message::SettingsCloseHiddenCountries => {
                if let Some(Modal::Settings(state)) = &mut self.modal {
                    state.hidden_countries_open = false;
                }
            }
            Message::SettingsHiddenQuery(query) => {
                if let Some(Modal::Settings(state)) = &mut self.modal {
                    state.hidden_query = query;
                }
            }
            Message::SettingsToggleHiddenCountry(code) => self.toggle_hidden_country(code),
            Message::SettingsClearHiddenCountries => {
                self.settings.hidden_countries.clear();
                self.apply_hidden_countries();
            }
            Message::SettingsClearCache => self.clear_image_cache(),
            Message::SettingsCacheCleared => {
                self.posters.clear();
                if let Some(Modal::Settings(state)) = &mut self.modal {
                    state.cache_cleared = true;
                }
            }
            _ => {}
        }
    }

    fn close_modal(&mut self) {
        let return_to_settings = matches!(
            self.modal,
            Some(Modal::SignIn(SignInModal {
                return_to_settings: true,
                ..
            })) | Some(Modal::SignOutConfirm)
        );
        self.modal = return_to_settings.then(|| Modal::Settings(SettingsModal::default()));
    }

    fn on_session_restored(&mut self, result: Result<Option<String>, AuthError>) {
        match result {
            Ok(Some(_)) => {
                self.signed_out_by_user = false;
                self.settings.user_id = self.client.user().map(|user| user.user_id);
                self.reload_account_views();
            }
            Ok(None) => {
                self.settings.user_id = None;
            }
            Err(error) => self.toast(error.describe()),
        }
    }

    fn submit_sign_in(&mut self) {
        let (username, password) = match &mut self.modal {
            Some(Modal::SignIn(state)) if !state.busy => {
                let user = state.username.trim().to_owned();
                let pass = state.password.as_str().to_owned();
                if user.is_empty() || pass.is_empty() {
                    state.error = Some(tr!("account-enter-credentials"));
                    return;
                }
                state.busy = true;
                state.error = None;
                (user, pass)
            }
            _ => return,
        };

        let client = Arc::clone(&self.client);
        let remote = self.remote.clone();
        runtime::spawn_async(
            remote,
            async move {
                let joined =
                    tokio::spawn(async move { client.login(&username, &password).await }).await;
                match joined {
                    Ok(Ok(profile)) => Ok(Arc::new(profile)),
                    Ok(Err(error)) => Err(AuthError::from(error)),
                    Err(_) => Err(AuthError::SignInStopped),
                }
            },
            Message::SignInFinished,
        );
    }

    fn on_sign_in_finished(&mut self, result: Result<Arc<UserProfile>, AuthError>) {
        match result {
            Ok(profile) => {
                self.signed_out_by_user = false;
                let return_to_settings = matches!(
                    self.modal,
                    Some(Modal::SignIn(SignInModal {
                        return_to_settings: true,
                        ..
                    }))
                );
                if !profile.is_session_persistent {
                    self.modal = Some(Modal::SessionOnlyNotice);
                } else {
                    self.settings.user_id = Some(profile.user_id.clone());
                    if return_to_settings {
                        self.modal = Some(Modal::Settings(SettingsModal::default()));
                    } else {
                        self.modal = None;
                    }
                }
                self.toast(tr!(
                    "account-signed-in-as",
                    user = profile.username.as_str()
                ));
                self.reload_account_views();
            }
            Err(error) => {
                let message = error.describe();
                if let Some(Modal::SignIn(state)) = &mut self.modal {
                    state.busy = false;
                    state.error = Some(message);
                    self.sender.focus("signin-password");
                } else {
                    self.toast(message);
                }
            }
        }
    }

    fn confirm_sign_out(&mut self) {
        self.signed_out_by_user = true;
        self.close_builtin_player();
        self.modal = Some(Modal::Settings(SettingsModal::default()));
        let client = Arc::clone(&self.client);
        let remote = self.remote.clone();
        runtime::spawn_async(
            remote,
            async move {
                let joined = tokio::spawn(async move { client.logout().await }).await;
                match joined {
                    Ok(Ok(())) => Ok(true),
                    Ok(Err(_)) => Ok(false),
                    Err(_) => Err(AuthError::SignOutStopped),
                }
            },
            Message::SignOutFinished,
        );
    }

    fn on_sign_out_finished(&mut self, result: Result<bool, AuthError>) {
        match result {
            Ok(true) => {
                self.settings.user_id = None;
                self.reload_account_views();
            }
            Ok(false) => {
                self.settings.user_id = None;
                self.reload_account_views();
                self.toast(tr!("account-sign-out-secret-kept"));
            }
            Err(error) => self.toast(error.describe()),
        }
    }

    fn toggle_hidden_country(&mut self, code: String) {
        if let Some(pos) = self
            .settings
            .hidden_countries
            .iter()
            .position(|existing| existing == &code)
        {
            self.settings.hidden_countries.remove(pos);
        } else {
            self.settings.hidden_countries.push(code);
        }
        self.apply_hidden_countries();
    }

    fn apply_hidden_countries(&mut self) {
        self.client
            .set_hidden_countries(self.settings.hidden_countries.clone());
        self.persist_settings();
        self.reload_filtered_views();
    }

    fn persist_settings(&self) {
        let snapshot = self.settings.clone();
        runtime::runtime().spawn(async move {
            let _ = tokio::task::spawn_blocking(move || {
                if let Err(error) = snapshot.save_preferences() {
                    tracing::warn!("Could not save settings: {error}");
                }
            })
            .await;
        });
    }

    fn clear_image_cache(&self) {
        runtime::spawn_blocking(self.remote.clone(), ImageCache::clear, |_| {
            Message::SettingsCacheCleared
        });
    }
}
