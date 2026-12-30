use super::persist_then_notify;
use crate::app::MovoApp;
use crate::error::PlaybackError;
use crate::message::{Area, Message};
use crate::playback::PlayRequest;
use crate::playback::builtin::{
    BuiltinPlayerSession, PlayerMode, PlayerStage, state_visually_changed,
};
use crate::runtime::{self, Account};
use crate::views::LoadState;
use meridian_toolkit::prelude::App;
use meridian_toolkit::testing::AppDriver;
use meridian_toolkit::video::VideoEvent;
use movo_core::client::RezkaClient;
use movo_core::client::models::{MediaDetails, MediaType, StreamBundle};
use movo_core::storage::history::WatchHistory;
use movo_core::storage::settings::AppSettings;
use movo_fake_provider::FakeProvider;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn sample_session(
    media_id: i64,
    account: Account,
    position: f64,
    duration: f64,
) -> BuiltinPlayerSession {
    let request = Arc::new(PlayRequest {
        details: MediaDetails {
            id: media_id,
            title: "Ordered Save".to_owned(),
            orig_title: None,
            url: format!("/films/{media_id}-ordered.html"),
            poster_url: None,
            poster_hq_url: None,
            description: String::new(),
            year: None,
            media_type: MediaType::Movie,
            rating_rezka: None,
            rating_imdb: None,
            rating_kp: None,
            genres: Vec::new(),
            countries: Vec::new(),
            directors: Vec::new(),
            actors: Vec::new(),
            duration: None,
            translators: Vec::new(),
            seasons: Vec::new(),
            franchises: Vec::new(),
            genre_links: Vec::new(),
            country_links: Vec::new(),
            directors_details: Vec::new(),
            actors_details: Vec::new(),
            ratings: Vec::new(),
            voice_ratings: Vec::new(),
            schedules: Vec::new(),
            related: Vec::new(),
            included_in: Vec::new(),
            from_collections: Vec::new(),
            has_trailer: false,
            has_posted_rating: false,
            favorite_category_ids: Vec::new(),
        },
        translator_id: 1,
        season: None,
        episode: None,
    });
    let bundle = Arc::new(StreamBundle {
        id: media_id,
        translator_id: 1,
        season: None,
        episode: None,
        streams: Vec::new(),
        subtitles: Vec::new(),
        storyboard_url: None,
        storyboard: Vec::new(),
        user_agent: String::new(),
        referer: String::new(),
    });
    let mut session =
        BuiltinPlayerSession::loading(1, PlayerMode::Modal, false, request, bundle, account, 0);
    session.last_position_secs = position;
    session.last_duration_secs = duration;
    session
}

#[test]
fn persist_then_notify_awaits_persist_before_triggering_refresh() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("current-thread tokio runtime");
    rt.block_on(async {
        let events = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
        let persist_events = Arc::clone(&events);
        let done_events = Arc::clone(&events);

        let task = tokio::spawn(async move {
            persist_then_notify(
                move || async move {
                    let _ = release_rx.await;
                    persist_events.lock().expect("lock").push("persist");
                    Ok(())
                },
                move || {
                    done_events.lock().expect("lock").push("refresh");
                },
            )
            .await;
        });

        for _ in 0..8 {
            tokio::task::yield_now().await;
        }
        assert!(
            events.lock().expect("lock").is_empty(),
            "refresh must not run before persist finishes"
        );

        let _ = release_tx.send(());
        task.await.expect("task completes");
        assert_eq!(*events.lock().expect("lock"), vec!["persist", "refresh"]);

        let err_events = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        let e1 = Arc::clone(&err_events);
        let e2 = Arc::clone(&err_events);
        persist_then_notify(
            move || async move {
                e1.lock().expect("lock").push("persist_err");
                Err(PlaybackError::SaveStopped)
            },
            move || {
                e2.lock().expect("lock").push("refresh_after_err");
            },
        )
        .await;
        assert_eq!(
            *err_events.lock().expect("lock"),
            vec!["persist_err", "refresh_after_err"]
        );
    });
}

#[test]
fn close_builtin_player_defers_refresh_until_progress_is_persisted() {
    let provider = FakeProvider::start().expect("fake provider");
    let client = Arc::new(RezkaClient::against(&provider.base_url()));
    let user = runtime::runtime()
        .block_on(client.login_session("tester", "secret"))
        .expect("sign in against fake provider");
    let account = Account {
        generation: client.account_generation(),
        user_id: user.user_id,
    };

    let media_id = 987_654_321;
    let driver = AppDriver::new(|sender| {
        MovoApp::with_client(sender, Arc::clone(&client), AppSettings::default(), false)
    });
    let mut app = MovoApp::with_client(
        driver.sender(),
        Arc::clone(&client),
        AppSettings::default(),
        false,
    );
    app.area = Area::Home;
    app.history.entries = LoadState::Ready(Arc::new(Vec::new()));
    app.player = Some(sample_session(media_id, account.clone(), 42.5, 120.0));

    assert!(app.update_changed(Message::PlayerClose));
    assert!(
        matches!(app.history.entries, LoadState::Ready(_)),
        "close_builtin_player must wait for persist completion before refreshing history"
    );

    let stale_account = Account {
        generation: account.generation + 99,
        user_id: account.user_id.clone(),
    };
    assert!(!app.update_changed(Message::PlayerProgressSaved(stale_account)));
    assert!(matches!(app.history.entries, LoadState::Ready(_)));

    assert!(app.update_changed(Message::PlayerProgressSaved(account.clone())));
    assert!(matches!(app.history.entries, LoadState::Idle));

    let end_to_end_id = 987_654_322;
    let mut live_driver = AppDriver::new(|sender| {
        let mut live_app =
            MovoApp::with_client(sender, Arc::clone(&client), AppSettings::default(), false);
        live_app.area = Area::Home;
        live_app.history.entries = LoadState::Ready(Arc::new(Vec::new()));
        live_app.player = Some(sample_session(end_to_end_id, account.clone(), 55.0, 180.0));
        live_app
    });
    live_driver.send(Message::PlayerClose);
    live_driver.run_until("history refreshed after persist", |d| {
        d.with(|state| matches!(state.history.entries, LoadState::Idle))
    });
    let saved = WatchHistory::load(&account.user_id)
        .expect("load watch history")
        .get_entry(end_to_end_id, None, None)
        .cloned()
        .expect("saved progress must exist on disk before history refresh runs");
    assert!((saved.position_secs - 55.0).abs() < 0.01);
    assert!((saved.duration_secs - 180.0).abs() < 0.01);
}

#[test]
fn ended_playback_defers_refresh_until_progress_is_persisted() {
    let provider = FakeProvider::start().expect("fake provider");
    let client = Arc::new(RezkaClient::against(&provider.base_url()));
    let user = runtime::runtime()
        .block_on(client.login_session("tester", "secret"))
        .expect("sign in against fake provider");
    let account = Account {
        generation: client.account_generation(),
        user_id: user.user_id,
    };

    let media_id = 987_654_323;
    let driver = AppDriver::new(|sender| {
        MovoApp::with_client(sender, Arc::clone(&client), AppSettings::default(), false)
    });
    let mut app = MovoApp::with_client(
        driver.sender(),
        Arc::clone(&client),
        AppSettings::default(),
        false,
    );
    app.area = Area::Home;
    app.history.entries = LoadState::Ready(Arc::new(Vec::new()));
    app.player = Some(sample_session(media_id, account.clone(), 95.0, 120.0));

    app.handle_player_ended();
    assert!(
        matches!(app.history.entries, LoadState::Ready(_)),
        "ended playback must wait for persist completion before refreshing history"
    );
    assert!(app.update_changed(Message::PlayerProgressSaved(account)));
    assert!(matches!(app.history.entries, LoadState::Idle));
}

fn open_live_player(provider: &FakeProvider) -> AppDriver<MovoApp> {
    let client = Arc::new(RezkaClient::against(&provider.base_url()));
    let _ = runtime::runtime()
        .block_on(client.login_session("tester", "secret"))
        .expect("sign in against fake provider");
    let mut app = AppDriver::with_size(1160.0, 760.0, move |sender| {
        MovoApp::with_client(sender, client, AppSettings::default(), false)
    });
    app.run_until("Home rails", |d| d.shows("Hot Now"));
    let card_name = app
        .texts()
        .into_iter()
        .find(|text| text.starts_with("Тихий поезд 1"))
        .expect("first poster visible");
    app.press_nth(&card_name, 0);
    app.run_until("Details loaded", |d| {
        d.texts()
            .iter()
            .any(|text| text.contains("Описание тайтла номер 1"))
    });
    if app.shows("Continue") {
        app.press("Continue");
    } else {
        app.press("Watch");
    }
    app.run_until("Player ready", |d| {
        d.shows("Minimize Player") && d.shows("Seek")
    });
    app
}

#[test]
fn hidden_controls_and_mini_mode_skip_position_rebuild_ticks() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = open_live_player(&provider);

    let base = app
        .with(|state| match &state.player.as_ref()?.stage {
            PlayerStage::Ready { state, .. } => Some((**state).clone()),
            _ => None,
        })
        .expect("ready video state");

    let mut ticked = base.clone();
    ticked.position += Duration::from_secs(3);
    ticked.volume = (base.volume * 0.5).max(0.1);
    ticked.muted = !base.muted;
    assert!(!state_visually_changed(&base, &ticked, false));
    assert!(state_visually_changed(&base, &ticked, true));

    let mut subtitled = base.clone();
    subtitled.subtitle_lines = vec!["Subtitle line".to_owned()];
    assert!(state_visually_changed(&base, &subtitled, false));

    let mut paused = base.clone();
    paused.playing = !base.playing;
    assert!(state_visually_changed(&base, &paused, false));

    app.send(Message::PlayerEvent(VideoEvent::TogglePlay));
    assert!(
        app.with(|state| state
            .player
            .as_ref()
            .is_some_and(|s| s.hide_timer.is_none())),
        "paused player must not hold an active controls auto-hide timer"
    );
    app.send(Message::PlayerClose);
    let _ = std::fs::remove_file(WatchHistory::file_path("42"));
}
