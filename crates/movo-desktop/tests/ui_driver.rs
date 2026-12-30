use meridian_toolkit::prelude::*;
use meridian_toolkit::testing::AppDriver;
use meridian_toolkit::tray::TrayEvent;
use meridian_toolkit::video::VideoEvent;
use movo::app::MovoApp;
use movo::message::{Message, PlayerShortcut};
use movo::playback::builtin::PlayerMode;
use movo_core::client::RezkaClient;
use movo_core::storage::settings::AppSettings;
use movo_fake_provider::{FakeProvider, Fault, FaultKind};
use std::sync::Arc;

fn driver_against(provider: &FakeProvider) -> AppDriver<MovoApp> {
    let url = provider.base_url();
    AppDriver::with_size(1160.0, 760.0, move |sender| {
        let client = Arc::new(RezkaClient::against(&url));
        MovoApp::with_client(sender, client, AppSettings::default(), false)
    })
}

#[test]
fn message_size_stays_compact() {
    let size = std::mem::size_of::<Message>();
    assert!(
        size <= 64,
        "Message grew to {size} bytes; keep large variants boxed/Arc'd"
    );
}

#[test]
fn wide_and_narrow_tab_navigation_and_home_cache() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);

    app.run_until("Home rails", |d| d.shows("Hot Now"));
    assert!(app.shows("Тихий поезд 1"));

    app.press("Catalog");
    app.run_until("Catalog grid", |d| d.shows("Забытый сад 4"));

    app.press("Collections");
    app.run_until("Collections grid", |d| d.shows("Подборка 2"));

    let announce_before = provider.requests_to("/announce").len();
    // Medium widths where the five-tab switcher still fits keep it in the top toolbar.
    app.resize(840.0, 760.0);
    assert!(app.shows("Подборка 2"));
    app.press("Home");
    assert!(app.shows("Hot Now"));
    assert_eq!(
        app.with(MovoApp::bottom_clearance),
        0.0,
        "840 px should keep the switcher in the top toolbar"
    );
    assert_eq!(
        app.texts().iter().filter(|text| *text == "Home").count(),
        1,
        "840 px should keep the switcher in the top toolbar without a duplicate title pill"
    );

    // Cramped widths above the 600 px narrow breakpoint move the text switcher
    // dynamically to the floating bottom bar and reveal the top title pill when
    // rendered font metrics exceed the toolbar middle width (minimal fontless
    // containers measure zero text advance and keep the switcher in the toolbar).
    app.resize(620.0, 760.0);
    assert!(app.shows("Hot Now"));
    let expected_at_620 = if app.with(MovoApp::bottom_clearance) > 0.0 {
        2
    } else {
        1
    };
    assert_eq!(
        app.texts().iter().filter(|text| *text == "Home").count(),
        expected_at_620,
        "title pill count at 620 px must match whether the switcher moved to the bottom bar"
    );

    // Narrow widths below 600 px switch to the compact icon bottom bar.
    app.resize(420.0, 680.0);
    assert!(app.shows("Hot Now"));
    assert!(
        app.with(MovoApp::bottom_clearance) > 0.0,
        "narrow width should reserve bottom clearance for the icon tab bar"
    );
    assert_eq!(
        app.texts().iter().filter(|text| *text == "Home").count(),
        1,
        "narrow width should show only the single title pill at the top"
    );
    app.resize(1160.0, 760.0);
    assert!(app.shows("Hot Now"));
    assert_eq!(
        app.with(MovoApp::bottom_clearance),
        0.0,
        "returning to wide width should move the switcher back to the top toolbar"
    );
    assert_eq!(
        app.texts().iter().filter(|text| *text == "Home").count(),
        1,
        "returning to wide width should move the switcher back to the top toolbar"
    );
    assert_eq!(
        provider.requests_to("/announce").len(),
        announce_before,
        "returning to Home should reuse loaded sections"
    );

    // Library areas show signed-out prompts cleanly from the narrow bar and toolbar.
    app.resize(420.0, 680.0);
    app.press("Favorites");
    assert!(app.shows("Sign In to See Your Favorites"));

    app.press("History");
    assert!(app.shows("Sign In to See Your History"));

    app.press("Notifications");
    assert!(app.shows("Sign In to See Notifications"));
}

#[test]
fn details_comments_actor_and_back_navigation() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);

    app.run_until("Home rails", |d| d.shows("Hot Now"));
    let card_name = app
        .texts()
        .into_iter()
        .find(|text| text.starts_with("Тихий поезд 1"))
        .expect("first poster visible");
    assert!(card_name.contains("Тихий поезд 1"));

    // Open the first series title from Home.
    app.press_nth(&card_name, 0);
    app.run_until("Details loaded", |d| {
        d.texts()
            .iter()
            .any(|text| text.contains("Описание тайтла номер 1"))
    });
    assert!(app.shows("Серия 1"));
    // Collapsing Season 1 hides its episodes; expanding Season 2 reveals its own.
    app.press("Сезон 1");
    assert!(!app.shows("Серия 1"));
    app.press("Сезон 2");
    assert!(app.shows("Серия 1"));

    let meta_lines: Vec<String> = app
        .texts()
        .into_iter()
        .filter(|text| text.contains("IMDb"))
        .collect();
    assert_eq!(meta_lines.len(), 1, "expected one metadata line with IMDb");
    assert_eq!(
        meta_lines[0].matches("IMDb").count(),
        1,
        "IMDb listed twice: {}",
        meta_lines[0]
    );
    assert!(
        meta_lines[0].starts_with("TV Series · "),
        "media type not localized: {}",
        meta_lines[0]
    );

    app.press("Comments");
    app.run_until("Comments loaded", |d| d.shows("Зритель 3"));
    app.shortcut("Escape");
    assert!(!app.shows("Зритель 3"));

    app.press("Иван Актёр");
    app.run_until("Actor profile", |d| d.shows("Filmography"));
    app.shortcut("<Alt>Left");
    assert!(
        app.texts()
            .iter()
            .any(|text| text.contains("Описание тайтла номер 1"))
    );

    app.shortcut("<Alt>Left");
    assert!(app.shows("Hot Now"));
}

#[test]
fn search_markup_stays_literal_and_recovers_from_provider_503() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);
    app.run_until("Home rails", |d| d.shows("Hot Now"));

    app.press("Search");
    assert!(app.shows("Search for Something"));

    app.send(Message::SearchPickQuery("разметка".to_owned()));
    app.run_until("Markup title", |d| {
        d.texts().iter().any(|text| text.contains("<b>Жирный</b>"))
    });

    provider.inject(Fault::always("/", FaultKind::Status(503)));
    app.send(Message::SearchPickQuery("тихий".to_owned()));
    app.run_until("Provider error", |d| {
        d.texts()
            .iter()
            .any(|text| text.contains("The provider is not answering properly"))
    });
    assert!(
        !app.texts().iter().any(|text| text.contains("503")),
        "transport status codes must stay off screen"
    );

    provider.clear_faults();
    app.press("Try Again");
    app.run_until("Recovered search", |d| d.shows("Тихий поезд 1"));
}

#[test]
fn settings_dialog_and_country_picker_flows() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);
    app.run_until("Home rails", |d| d.shows("Hot Now"));

    app.shortcut("<Control>comma");
    assert!(app.shows("HDRezka Account"));
    assert!(app.shows("Not Signed In"));

    app.press("Playback");
    assert!(app.shows("Built-in"));
    assert!(app.shows("Default Quality"));
    assert!(app.shows("Auto-Next Episode"));

    app.press("Listings");
    assert!(app.shows("Hidden Countries"));
    app.press("Hidden Countries");
    assert!(app.shows("Japan"));

    // Escape closes the subpage back to Settings tabs, then closes Settings.
    app.shortcut("Escape");
    assert!(app.shows("Clear Image Cache"));
    app.shortcut("Escape");
    assert!(!app.shows("Clear Image Cache"));

    // Catalog country picker opens and selects Japan.
    app.press("Catalog");
    app.run_until("Catalog grid", |d| d.shows("Забытый сад 4"));
    app.press("All Countries");
    assert!(app.shows("Japan"));
    app.press("Japan");
    assert!(app.shows("Country: Japan"));
}

#[test]
fn window_close_hides_to_tray_and_quit_exits() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);
    app.run_until("Home rails", |d| d.shows("Hot Now"));

    assert!(app.with(|state| state.shows()));
    app.send(Message::WindowCloseRequested);
    assert!(!app.with(|state| state.shows()));

    app.send(Message::WindowShow(None));
    assert!(app.with(|state| state.shows()));

    app.shortcut("<Control>question");
    assert!(app.shows("Quit"));
    assert!(app.shows("Open Preferences"));
    app.shortcut("Escape");

    app.send(Message::Tray(Box::new(TrayEvent::MenuItem {
        id: "quit".to_owned(),
        activation_token: None,
    })));
    assert!(app.quit_requested());
}

#[test]
fn update_changed_skips_noop_poster_and_pop_messages() {
    let provider = FakeProvider::start().expect("fake provider");
    let driver = driver_against(&provider);
    let client = Arc::new(RezkaClient::against(&provider.base_url()));
    let mut state = MovoApp::with_client(driver.sender(), client, AppSettings::default(), false);

    assert!(!state.update_changed(Message::PostersLoaded));
    assert!(!state.update_changed(Message::PopTo(1)));
    assert!(!state.update_changed(Message::WindowGeometryChanged {
        width: 1140.0,
        height: 760.0,
    }));
    assert!(!state.update_changed(Message::WindowGeometryChanged {
        width: 720.0,
        height: 760.0,
    }));
    assert!(!state.update_changed(Message::PlayerDetachedGeometry {
        width: 800.0,
        height: 450.0,
    }));
    assert!(state.update_changed(Message::OpenSettings));
}

#[test]
fn failed_sign_in_keeps_focus_on_password_for_retry() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);
    app.run_until("Home rails", |d| d.shows("Hot Now"));

    app.shortcut("<Control>comma");
    app.press("Sign In");
    app.type_into("Username or Email", "tester");
    app.type_into("Password", "wrong");
    app.press("Sign In");
    app.run_until("Invalid credentials error", |d| {
        d.shows("Неверный логин или пароль")
    });
    assert_eq!(app.focused().as_deref(), Some("Password"));
    assert_eq!(app.value_of("Username or Email").as_deref(), Some("tester"));
}

fn sign_in_tester(app: &mut AppDriver<MovoApp>) {
    app.shortcut("<Control>comma");
    app.press("Sign In");
    app.type_into("Username or Email", "tester");
    app.type_into("Password", "secret");
    app.press("Sign In");
    app.run_until("Signed in", |d| {
        !d.shows("Username or Email")
            && (d.shows("tester") || d.shows("Signed In for This Session Only"))
    });
    app.shortcut("Escape");
    if app.shows("HDRezka Account") {
        app.shortcut("Escape");
    }
}

#[test]
fn builtin_player_modal_mini_detach_fullscreen_and_error_recovery() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);
    app.run_until("Home rails", |d| d.shows("Hot Now"));

    sign_in_tester(&mut app);
    app.run_until("Home reloaded", |d| d.shows("Тихий поезд 1"));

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

    // Trigger stream failure first to verify the error card and Open Externally fallback.
    provider.inject(Fault::always("/stream/", FaultKind::Status(503)));
    if app.shows("Continue") {
        app.press("Continue");
    } else {
        app.press("Watch");
    }
    app.run_until("Player failed", |d| d.shows("Playback Could Not Start"));
    assert!(app.shows("Try Again"));
    assert!(app.shows("Open Externally"));

    // Clear the fault and retry to open the real HTTP range MP4 stream.
    provider.clear_faults();
    app.press("Try Again");
    app.run_until("Player ready", |d| {
        d.shows("Minimize Player") && d.shows("Detach Player") && d.shows("Seek")
    });

    // Controls auto-hide when the hide timer fires during playback and toggle on tap or wake.
    app.run_until("Controls auto-hide while playing", |d| {
        !d.shows("Minimize Player") && !d.shows("Seek")
    });
    app.send(Message::PlayerToggleControls);
    assert!(app.shows("Minimize Player") && app.shows("Seek"));
    app.send(Message::PlayerToggleControls);
    assert!(!app.shows("Minimize Player") && !app.shows("Seek"));
    app.send(Message::PlayerRevealControls);
    assert!(app.shows("Minimize Player") && app.shows("Seek"));

    // Minimize into the non-modal attached mini-player so Details stays accessible.
    app.press("Minimize Player");
    app.run_until("Details accessible beside mini-player", |d| {
        d.shows("Expand Player") && d.shows("Comments")
    });

    // Detach into an independent ExtraWindow, then attach back to Modal.
    app.press("Detach Player");
    assert_eq!(app.with(|state| state.windows().len()), 1);
    assert!(!app.shows("Expand Player"));

    app.send(Message::PlayerSetMode(PlayerMode::Modal));
    assert_eq!(app.with(|state| state.windows().len()), 0);
    assert!(app.shows("Minimize Player"));

    // Fullscreen toggles via button and via stage double-click/double-tap (without the trailing
    // single-tap from the second press immediately hiding controls).
    app.press("Fullscreen");
    assert_eq!(app.fullscreen_asked(), Some(true));
    app.shortcut("Escape");
    assert_eq!(app.fullscreen_asked(), Some(false));
    assert!(app.shows("Minimize Player"));

    app.send(Message::PlayerStageDoubleTap);
    app.send(Message::PlayerToggleControls);
    assert_eq!(app.fullscreen_asked(), Some(true));
    assert!(app.shows("Minimize Player"));
    app.send(Message::PlayerStageDoubleTap);
    app.send(Message::PlayerToggleControls);
    assert_eq!(app.fullscreen_asked(), Some(false));
    assert!(app.shows("Minimize Player"));

    // Touch vertical drag on the left half adjusts volume and shows the percentage HUD;
    // pointer vertical drag is ignored.
    let pointer_drag = |phase, dy| {
        Message::PlayerStageDrag(Box::new(
            Drag::new(phase)
                .finger(Finger::Pointer)
                .x(180.0)
                .y(320.0 + dy)
                .dy(dy),
        ))
    };
    app.send(pointer_drag(DragPhase::Began, 40.0));
    app.send(pointer_drag(DragPhase::Moved, 120.0));
    app.send(pointer_drag(DragPhase::Ended, 120.0));
    assert!(
        !app.texts().iter().any(|text| text.ends_with('%')),
        "pointer drag must not trigger touch slide HUD"
    );

    let touch_drag = |phase, dy| {
        Message::PlayerStageDrag(Box::new(
            Drag::new(phase)
                .finger(Finger::Touch(1))
                .x(180.0)
                .y(320.0 + dy)
                .dy(dy),
        ))
    };
    app.send(touch_drag(DragPhase::Began, 60.0));
    app.send(touch_drag(DragPhase::Moved, 140.0));
    assert!(
        app.texts().iter().any(|text| text.ends_with('%')),
        "left-side touch drag should render the volume HUD"
    );
    app.send(touch_drag(DragPhase::Ended, 140.0));
    app.run_until("Gesture HUD auto-hides", |d| {
        !d.texts().iter().any(|text| text.ends_with('%'))
    });

    app.shortcut("Escape");
    assert!(!app.shows("Minimize Player"));
    app.run_until("Details restored after close", |d| d.shows("Comments"));

    let history_file = movo_core::storage::history::WatchHistory::file_path("42");
    let _ = std::fs::remove_file(&history_file);
}

#[test]
fn sign_out_closes_player_and_stale_home_or_rating_replies_are_ignored() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);
    app.run_until("Home rails", |d| d.shows("Hot Now"));

    sign_in_tester(&mut app);
    app.run_until("Home reloaded", |d| d.shows("Тихий поезд 1"));

    // A superseded signed-out HomeLoaded reply with empty continue_watching must not overwrite Home.
    app.send(Message::HomeLoaded {
        request_id: 0,
        sections: Arc::new(movo::runtime::Guarded {
            account: None,
            result: Ok(Vec::new()),
        }),
        continue_watching: Arc::new(movo::runtime::Guarded {
            account: None,
            result: Ok(Vec::new()),
        }),
    });
    assert!(app.shows("Hot Now"));

    // Open Settings and verify a stale RatingSubmitted for another title leaves Settings open.
    app.shortcut("<Control>comma");
    assert!(app.shows("HDRezka Account"));
    app.send(Message::RatingSubmitted {
        post_id: 999_999,
        rating: 8,
        loaded: Arc::new(movo::runtime::Guarded {
            account: None,
            result: Ok(()),
        }),
    });
    assert!(app.shows("HDRezka Account"));
    app.shortcut("Escape");

    // Start built-in player, minimize to mini-player, then sign out: player must close.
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
    app.run_until("Player ready", |d| d.shows("Minimize Player"));
    app.press("Minimize Player");
    app.run_until("Mini-player visible", |d| d.shows("Expand Player"));

    app.send(Message::ConfirmSignOut);
    assert!(!app.shows("Expand Player"));

    let history_file = movo_core::storage::history::WatchHistory::file_path("42");
    let _ = std::fs::remove_file(&history_file);
}

#[test]
fn escape_closes_search_back_to_previous_or_home() {
    let provider = FakeProvider::start().expect("fake provider");
    let mut app = driver_against(&provider);
    app.run_until("Home rails", |d| d.shows("Hot Now"));

    // Ctrl+F from Home opens Search; Escape returns to Home.
    app.shortcut("<Control>f");
    assert!(app.shows("Search for Something"));
    app.shortcut("Escape");
    assert!(app.shows("Hot Now"));

    // Ctrl+F from Catalog opens Search; Escape returns to Catalog.
    app.press("Catalog");
    app.run_until("Catalog grid", |d| d.shows("Забытый сад 4"));
    app.shortcut("<Control>f");
    assert!(app.shows("Search for Something"));

    // Open a modal from Search: first Escape closes the modal, second closes Search.
    app.press("Country");
    assert!(app.shows("Japan"));
    app.shortcut("Escape");
    assert!(!app.shows("Japan"));
    assert!(app.shows("Search for Something"));

    // Run a search, open Details, then pop Details with Escape before closing Search.
    app.send(Message::SearchPickQuery("тихий".to_owned()));
    app.run_until("Search results", |d| d.shows("Тихий поезд 1"));
    let card_name = app
        .texts()
        .into_iter()
        .find(|text| text.starts_with("Тихий поезд 1"))
        .expect("search result visible");
    app.press_nth(&card_name, 0);
    app.run_until("Details loaded", |d| {
        d.texts()
            .iter()
            .any(|text| text.contains("Описание тайтла номер 1"))
    });
    app.shortcut("Escape");
    assert!(app.shows("Тихий поезд 1"));

    // Verify narrow and wide Search views render cleanly and Escape returns to Catalog.
    app.resize(360.0, 640.0);
    assert!(app.shows("Тихий поезд 1"));
    app.resize(1280.0, 800.0);
    assert!(app.shows("Тихий поезд 1"));
    app.shortcut("Escape");
    assert!(app.shows("Забытый сад 4"));

    // Starting directly in Search (no prior area) renders recent searches at narrow/wide
    // widths and returns to Home on Escape.
    let url = provider.base_url();
    let mut search_first = AppDriver::with_size(1160.0, 760.0, move |sender| {
        let client = Arc::new(RezkaClient::against(&url));
        let settings = AppSettings {
            initial_view: "search".to_owned(),
            ..AppSettings::default()
        };
        MovoApp::with_client(sender, client, settings, false)
    });
    assert!(search_first.shows("Search for Something"));
    search_first.send(Message::SearchRecentLoaded(Arc::new(
        movo::runtime::Guarded {
            account: None,
            result: Ok(vec!["тихий".to_owned(), "сад".to_owned()]),
        },
    )));
    assert!(search_first.shows("Recent Searches"));
    assert!(search_first.shows("тихий"));
    search_first.resize(360.0, 640.0);
    assert!(search_first.shows("Recent Searches"));
    search_first.resize(1280.0, 800.0);
    search_first.shortcut("Escape");
    search_first.run_until("Home rails after Escape from initial Search", |d| {
        d.shows("Hot Now")
    });
}

fn open_scrolled_details(provider: &FakeProvider) -> (AppDriver<MovoApp>, f32) {
    let client = Arc::new(RezkaClient::against(&provider.base_url()));
    let _ = movo::runtime::runtime()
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
    app.scroll_in("Comments", 220.0);
    let offset = app.with(MovoApp::active_scroll_offset);
    assert!(
        offset > 50.0,
        "details scroll offset should advance before opening player, got {offset}"
    );
    (app, offset)
}

fn open_modal_player(app: &mut AppDriver<MovoApp>) {
    if app.shows("Continue") {
        app.press("Continue");
    } else {
        app.press("Watch");
    }
    app.run_until("Player ready", |d| {
        d.shows("Minimize Player") && d.shows("Seek")
    });
}

#[test]
fn modal_player_unmounts_pages_preserves_scroll_and_stays_quiet_when_hidden() {
    let provider = FakeProvider::start().expect("fake provider");
    let (mut app, saved_offset) = open_scrolled_details(&provider);
    open_modal_player(&mut app);

    assert!(!app.shows("Comments"));
    assert!(!app.shows("Hot Now"));
    assert!(!app.shows("Catalog"));
    assert!(
        !app.texts()
            .iter()
            .any(|text| text.contains("Описание тайтла номер 1")),
        "details page text stayed mounted behind modal player"
    );

    app.press("Fullscreen");
    assert_eq!(app.fullscreen_asked(), Some(true));
    app.run_until("Fullscreen controls hidden", |d| {
        !d.shows("Minimize Player") && !d.shows("Seek")
    });
    assert!(
        app.texts()
            .iter()
            .all(|text| text == "Субтитр тестовой записи"),
        "expected only active subtitle text while fullscreen controls are hidden, got {:?}",
        app.texts()
    );

    app.send(Message::PlayerShortcut(PlayerShortcut::SeekForward));
    assert!(app.shows("Minimize Player"));
    app.send(Message::PlayerEvent(VideoEvent::TogglePlay));
    assert!(app.shows("Minimize Player"));
    assert!(!app.shows("Loading video…"));

    app.shortcut("Escape");
    assert_eq!(app.fullscreen_asked(), Some(false));
    app.press("Minimize Player");
    app.run_until("Details restored beside mini-player", |d| {
        d.shows("Expand Player") && d.shows("Comments")
    });
    let mini_offset = app.with(MovoApp::active_scroll_offset);
    assert!(
        (mini_offset - saved_offset).abs() < 2.0,
        "mini scroll mismatch: saved={saved_offset}, restored={mini_offset}"
    );

    app.press("Expand Player");
    assert!(!app.shows("Comments"));
    app.shortcut("Escape");
    app.run_until("Details restored after closing player", |d| {
        d.shows("Comments")
    });
    let closed_offset = app.with(MovoApp::active_scroll_offset);
    assert!(
        (closed_offset - saved_offset).abs() < 2.0,
        "close scroll mismatch: saved={saved_offset}, restored={closed_offset}"
    );
    let _ = std::fs::remove_file(movo_core::storage::history::WatchHistory::file_path("42"));
}
