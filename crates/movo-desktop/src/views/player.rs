use crate::i18n::tr;
use crate::message::Message;
use crate::playback::builtin::{
    BuiltinPlayerSession, GestureHud, PLAYER_WINDOW_KEY, PlayerMode, PlayerStage, StageGestureKind,
};
use meridian_toolkit::video::{VideoEvent, VideoPlayer, VideoState};
use meridian_toolkit::{paint, prelude::*, style::DIM};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const KEYBOARD_SEEK_STEP: Duration = Duration::from_secs(5);
const KEYBOARD_VOLUME_STEP: f32 = 0.05;
const POINTER_WAKE_THROTTLE: Duration = Duration::from_millis(500);
const STAGE_BG: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const MINI_BG: [f32; 4] = [0.05, 0.05, 0.06, 0.96];
const MINI_BORDER: [f32; 4] = [1.0, 1.0, 1.0, 0.14];
const WHITE_TEXT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

const MINI_WIDE_SIZE: (f32, f32) = (320.0, 180.0);
const MINI_NARROW_SIZE: (f32, f32) = (240.0, 135.0);
const DETACHED_SIZE: (u32, u32) = (960, 540);
const DETACHED_MIN_SIZE: (u32, u32) = (420, 260);

#[derive(Clone)]
enum StageSnapshot {
    Loading,
    Ready {
        player: VideoPlayer,
        state: Box<VideoState>,
    },
    Failed(String),
}

impl StageSnapshot {
    fn from_session(session: &BuiltinPlayerSession) -> Self {
        match &session.stage {
            PlayerStage::Loading => Self::Loading,
            PlayerStage::Ready { player, state } => Self::Ready {
                player: player.clone(),
                state: state.clone(),
            },
            PlayerStage::Failed(error) => Self::Failed(error.clone()),
        }
    }

    fn active_error(&self) -> Option<&str> {
        match self {
            Self::Failed(error) => Some(error.as_str()),
            Self::Ready { state, .. } => state.error.as_deref(),
            Self::Loading => None,
        }
    }
}

pub fn modal_overlay(
    session: &BuiltinPlayerSession,
    fullscreen: bool,
    sender: Sender<Message>,
) -> View<Message> {
    let snapshot = StageSnapshot::from_session(session);
    let show_chrome = session.controls_visible || snapshot.active_error().is_some();
    let stage = stage_content(&snapshot, session.gesture_hud);

    let mut box_view = lightbox(stage, Message::PlayerEscape).scrim_opacity(0.94);

    if show_chrome {
        box_view = box_view.top(modal_top_bar(
            session.title(),
            session.has_previous_episode(),
            session.has_next_episode(),
            fullscreen,
        ));
    }

    if show_chrome
        && let StageSnapshot::Ready { player, state } = &snapshot
        && state.error.is_none()
    {
        box_view = box_view.bottom(
            player
                .controls(Message::PlayerEvent)
                .margin(Insets::all(12.0)),
        );
    }

    let view: View<Message> = attach_pointer_wake(
        box_view.into(),
        sender,
        Rc::clone(&session.last_pointer_wake),
        session.controls_visible,
    );
    attach_player_shortcuts(view, &snapshot, fullscreen).key("modal-player")
}

pub fn mini_overlay(
    session: &BuiltinPlayerSession,
    narrow: bool,
    bottom_bar_visible: bool,
) -> View<Message> {
    let snapshot = StageSnapshot::from_session(session);
    let (width, height) = if narrow {
        MINI_NARROW_SIZE
    } else {
        MINI_WIDE_SIZE
    };
    let bottom_margin = if bottom_bar_visible { 84.0 } else { 16.0 };

    let content: View<Message> = match &snapshot {
        StageSnapshot::Loading => overlay![
            spinner()
                .accessible_name(tr!("player-loading"))
                .align(Align::Center, Align::Center)
        ]
        .expand()
        .on_press(Message::PlayerSetMode(PlayerMode::Modal))
        .into(),
        StageSnapshot::Ready { player, state } if state.error.is_none() => overlay![
            player.surface(),
            empty()
                .expand()
                .on_press(Message::PlayerSetMode(PlayerMode::Modal))
        ]
        .expand()
        .into(),
        _ => overlay![
            label(tr!("player-failed-short"))
                .font(Font::SMALL.bold())
                .color(WHITE_TEXT)
                .align(Align::Center, Align::Center)
        ]
        .expand()
        .on_press(Message::PlayerSetMode(PlayerMode::Modal))
        .into(),
    };

    let controls = mini_controls_bar(session.title(), &snapshot);

    overlay![content, controls]
        .fixed_width(width)
        .min_height(height)
        .max_height(height)
        .background(MINI_BG)
        .border(1.0, MINI_BORDER)
        .radius(14.0)
        .clip()
        .input_region()
        .align(Align::End, Align::End)
        .margin(Insets {
            top: 0.0,
            right: 16.0,
            bottom: bottom_margin,
            left: 16.0,
        })
        .fade_scaled(Spring::SWIFT, 0.92)
        .key("mini-player")
        .into()
}

struct DetachedView {
    title: String,
    has_prev: bool,
    has_next: bool,
    snapshot: StageSnapshot,
    controls_visible: bool,
    gesture_hud: Option<GestureHud>,
    sender: Sender<Message>,
    last_wake: Rc<Cell<Option<Instant>>>,
}

pub fn detached_window(
    session: &BuiltinPlayerSession,
    sender: Sender<Message>,
) -> ExtraWindow<Message> {
    let window_title = session.title();
    let spec = DetachedView {
        title: window_title.clone(),
        has_prev: session.has_previous_episode(),
        has_next: session.has_next_episode(),
        snapshot: StageSnapshot::from_session(session),
        controls_visible: session.controls_visible,
        gesture_hud: session.gesture_hud,
        sender,
        last_wake: Rc::clone(&session.last_pointer_wake),
    };

    ExtraWindow::new(PLAYER_WINDOW_KEY, window_title, move |win_cx| {
        let page = detached_page(spec, win_cx.fullscreen());
        Body::page(page)
            .on_close(Message::PlayerClose)
            .on_window_change(|geo| Message::PlayerDetachedGeometry {
                width: geo.width,
                height: geo.height,
            })
    })
    .size(DETACHED_SIZE.0, DETACHED_SIZE.1)
    .min_size(DETACHED_MIN_SIZE.0, DETACHED_MIN_SIZE.1)
    .independent()
    .window_menu(false)
}

fn detached_page(spec: DetachedView, fullscreen: bool) -> Page<Message> {
    let show_chrome = spec.controls_visible || spec.snapshot.active_error().is_some();
    let stage = stage_content(&spec.snapshot, spec.gesture_hud);
    let controls = match &spec.snapshot {
        StageSnapshot::Ready { player, state } if show_chrome && state.error.is_none() => Some(
            player
                .controls(Message::PlayerEvent)
                .align(Align::Fill, Align::End)
                .margin(Insets::all(12.0)),
        ),
        _ => None,
    };
    let combined = attach_pointer_wake(
        overlay![stage, ..controls].expand().into(),
        spec.sender,
        spec.last_wake,
        spec.controls_visible,
    );
    let mut stage_with_keys = attach_player_shortcuts(combined, &spec.snapshot, fullscreen);
    if fullscreen {
        stage_with_keys = stage_with_keys.shortcut("Escape", Message::PlayerSetFullscreen(false));
    }

    let mut page = Page::new(stage_with_keys)
        .title(spec.title)
        .under_toolbar()
        .background(STAGE_BG)
        .toolbar_hidden(!show_chrome);

    if spec.has_prev {
        page = page.action(
            icon_button(
                "media-skip-backward-symbolic",
                tr!("player-previous-episode"),
            )
            .on_press(Message::PlayerPreviousEpisode),
        );
    }
    if spec.has_next {
        page = page.action(
            icon_button("media-skip-forward-symbolic", tr!("player-next-episode"))
                .on_press(Message::PlayerNextEpisode),
        );
    }
    page.action(
        icon_button("window-minimize-symbolic", tr!("player-minimize"))
            .on_press(Message::PlayerSetMode(PlayerMode::Mini)),
    )
    .action(
        icon_button("view-pin-symbolic", tr!("player-attach"))
            .on_press(Message::PlayerSetMode(PlayerMode::Modal)),
    )
    .action(fullscreen_button(fullscreen))
}

fn attach_pointer_wake(
    view: View<Message>,
    sender: Sender<Message>,
    last_wake: Rc<Cell<Option<Instant>>>,
    controls_visible: bool,
) -> View<Message> {
    view.on_pointer_direct(move |event| {
        if matches!(
            event,
            PointerEvent::Enter { .. } | PointerEvent::Motion { .. }
        ) {
            let now = Instant::now();
            let due = !controls_visible
                || last_wake
                    .get()
                    .is_none_or(|prev| now.duration_since(prev) >= POINTER_WAKE_THROTTLE);
            if due {
                last_wake.set(Some(now));
                sender.send(Message::PlayerRevealControls);
            }
        }
        false
    })
}

fn stage_content(snapshot: &StageSnapshot, hud: Option<GestureHud>) -> View<Message> {
    if let Some(error) = snapshot.active_error() {
        return error_stage(error);
    }
    match snapshot {
        StageSnapshot::Loading => loading_stage(),
        StageSnapshot::Ready { player, .. } => {
            let subs = player.subtitle_overlay();
            let hud_overlay = hud.map(gesture_hud_pill);
            overlay![player.surface(), ..subs, ..hud_overlay]
                .expand()
                .background(STAGE_BG)
                .input_region()
                .on_tap(Message::PlayerToggleControls)
                .on_double_click(Message::PlayerStageDoubleTap)
                .on_double_tap(Message::PlayerStageDoubleTap)
                .on_drag_along(Axis::Down, |drag| Message::PlayerStageDrag(Box::new(drag)))
                .key("player-stage")
                .into()
        }
        StageSnapshot::Failed(error) => error_stage(error),
    }
}

fn gesture_hud_pill(hud: GestureHud) -> View<Message> {
    let icon_name = match hud.kind {
        StageGestureKind::Volume => volume_icon_name(hud.level),
        StageGestureKind::Brightness => "display-brightness-symbolic",
    };
    let percent = format!("{}%", (hud.level * 100.0).round().clamp(0.0, 100.0) as u8);
    let content = row![
        icon(icon_name, 18.0)
            .color(WHITE_TEXT)
            .align(Align::Center, Align::Center),
        progress(paint::ACCENT, hud.level)
            .fixed_width(112.0)
            .align(Align::Center, Align::Center),
        label(percent)
            .font(Font::SMALL.bold())
            .color(WHITE_TEXT)
            .fixed_width(36.0)
            .align(Align::End, Align::Center),
    ]
    .spacing(10.0)
    .align(Align::Center, Align::Center);

    pill(content, Insets::xy(14.0, 8.0))
        .align(Align::Center, Align::Start)
        .margin(Insets {
            top: 72.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .fade_transition(Spring::QUICK)
        .key("player-gesture-hud")
}

fn volume_icon_name(level: f32) -> &'static str {
    if level <= 0.005 {
        "audio-volume-muted-symbolic"
    } else if level < 0.34 {
        "audio-volume-low-symbolic"
    } else if level < 0.67 {
        "audio-volume-medium-symbolic"
    } else {
        "audio-volume-high-symbolic"
    }
}

fn loading_stage() -> View<Message> {
    let body = col![
        spinner()
            .accessible_name(tr!("player-loading"))
            .align(Align::Center, Align::Center),
        label(tr!("player-loading"))
            .font(Font::BODY)
            .color(WHITE_TEXT)
            .opacity(DIM)
            .align(Align::Center, Align::Center),
    ]
    .spacing(12.0)
    .align(Align::Center, Align::Center);

    overlay![body]
        .expand()
        .background(STAGE_BG)
        .input_region()
        .on_tap(Message::PlayerToggleControls)
        .on_double_click(Message::PlayerStageDoubleTap)
        .on_double_tap(Message::PlayerStageDoubleTap)
        .key("player-stage")
        .into()
}

fn error_stage(error: &str) -> View<Message> {
    let actions = row![
        button(tr!("try-again"))
            .suggested()
            .on_press(Message::PlayerRetry),
        button(tr!("player-open-external")).on_press(Message::PlayerOpenExternal),
        button(tr!("close")).flat().on_press(Message::PlayerClose),
    ]
    .spacing(8.0)
    .align(Align::Center, Align::Center);

    let inner = col![
        label(tr!("player-failed-title"))
            .font(Font::TITLE)
            .align(Align::Center, Align::Center),
        label(error.to_owned())
            .font(Font::BODY)
            .opacity(DIM)
            .wrap_words()
            .align(Align::Center, Align::Center),
        actions,
    ]
    .spacing(12.0)
    .margin(Insets::all(24.0))
    .align(Align::Center, Align::Center);

    let card = overlay![inner]
        .max_width(460.0)
        .background(paint::CARD)
        .border(1.0, paint::CARD_RIM)
        .radius(16.0)
        .align(Align::Center, Align::Center);

    overlay![card]
        .expand()
        .background(STAGE_BG)
        .input_region()
        .absorbs_presses()
        .into()
}

fn modal_top_bar(title: String, has_prev: bool, has_next: bool, fullscreen: bool) -> View<Message> {
    let title_pill = pill(
        label(title)
            .font(Font::BODY.bold())
            .ellipsize()
            .align(Align::Center, Align::Center),
        Insets::xy(16.0, 0.0),
    )
    .input_region();

    let mut action_buttons: Vec<Button<Message>> = Vec::with_capacity(5);
    if has_prev {
        action_buttons.push(
            icon_button(
                "media-skip-backward-symbolic",
                tr!("player-previous-episode"),
            )
            .flat()
            .on_glass()
            .on_press(Message::PlayerPreviousEpisode),
        );
    }
    if has_next {
        action_buttons.push(
            icon_button("media-skip-forward-symbolic", tr!("player-next-episode"))
                .flat()
                .on_glass()
                .on_press(Message::PlayerNextEpisode),
        );
    }
    action_buttons.push(
        icon_button("window-minimize-symbolic", tr!("player-minimize"))
            .flat()
            .on_glass()
            .on_press(Message::PlayerSetMode(PlayerMode::Mini)),
    );
    action_buttons.push(
        icon_button("external-link-symbolic", tr!("player-detach"))
            .flat()
            .on_glass()
            .on_press(Message::PlayerSetMode(PlayerMode::Detached)),
    );
    action_buttons.push(fullscreen_button(fullscreen).flat().on_glass());

    let actions_capsule = capsule(action_buttons).input_region();
    let close_pill = capsule([icon_button("window-close-symbolic", tr!("close"))
        .flat()
        .on_glass()
        .on_press(Message::PlayerClose)])
    .input_region();

    let trailing = row![actions_capsule, close_pill]
        .spacing(8.0)
        .align(Align::End, Align::Center)
        .margin(Insets::default().left(8.0));

    centered_row(empty(), title_pill, trailing).margin(Insets::xy(12.0, 10.0))
}

fn mini_controls_bar(title: String, snapshot: &StageSnapshot) -> View<Message> {
    let play_btn = match snapshot {
        StageSnapshot::Ready { state, .. } if state.error.is_none() => {
            let (icon_name, accessible) = if state.playing {
                ("media-playback-pause-symbolic", tr!("player-pause"))
            } else {
                ("media-playback-start-symbolic", tr!("player-play"))
            };
            Some(
                icon_button(icon_name, accessible)
                    .flat()
                    .small()
                    .on_glass()
                    .on_press(Message::PlayerEvent(VideoEvent::TogglePlay)),
            )
        }
        _ => None,
    };

    let expand_btn = icon_button("window-maximize-symbolic", tr!("player-expand"))
        .flat()
        .small()
        .on_glass()
        .on_press(Message::PlayerSetMode(PlayerMode::Modal));
    let detach_btn = icon_button("external-link-symbolic", tr!("player-detach"))
        .flat()
        .small()
        .on_glass()
        .on_press(Message::PlayerSetMode(PlayerMode::Detached));
    let close_btn = icon_button("window-close-symbolic", tr!("close"))
        .flat()
        .small()
        .on_glass()
        .on_press(Message::PlayerClose);

    let title_label = label(title)
        .font(Font::SMALL.bold())
        .ellipsize()
        .align(Align::Start, Align::Center)
        .expand_width();

    let bar = row![title_label, ..play_btn, expand_btn, detach_btn, close_btn]
        .spacing(2.0)
        .align(Align::Fill, Align::Center)
        .margin(Insets::xy(4.0, 0.0));

    menu_card(bar)
        .input_region()
        .align(Align::Fill, Align::End)
        .margin(Insets::all(6.0))
}

fn fullscreen_button(fullscreen: bool) -> Button<Message> {
    let (icon_name, accessible) = if fullscreen {
        ("window-restore-symbolic", tr!("player-exit-fullscreen"))
    } else {
        ("view-fullscreen-symbolic", tr!("player-fullscreen"))
    };
    icon_button(icon_name, accessible).on_press(Message::PlayerSetFullscreen(!fullscreen))
}

fn attach_player_shortcuts(
    mut view: View<Message>,
    snapshot: &StageSnapshot,
    fullscreen: bool,
) -> View<Message> {
    view = view
        .shortcut("f", Message::PlayerSetFullscreen(!fullscreen))
        .shortcut("F11", Message::PlayerSetFullscreen(!fullscreen));

    let StageSnapshot::Ready { state, .. } = snapshot else {
        return view;
    };
    if state.error.is_some() {
        return view;
    }

    let back = state.position.saturating_sub(KEYBOARD_SEEK_STEP);
    let forward = (state.position + KEYBOARD_SEEK_STEP).min(state.duration);
    view = view
        .shortcut("Space", Message::PlayerEvent(VideoEvent::TogglePlay))
        .shortcut("m", Message::PlayerEvent(VideoEvent::ToggleMute))
        .shortcut("Left", Message::PlayerEvent(VideoEvent::Seek(back)))
        .shortcut("Right", Message::PlayerEvent(VideoEvent::Seek(forward)));

    if state.has_audio {
        let louder = (state.volume + KEYBOARD_VOLUME_STEP).clamp(0.0, 1.0);
        let quieter = (state.volume - KEYBOARD_VOLUME_STEP).clamp(0.0, 1.0);
        view = view
            .shortcut("Up", Message::PlayerEvent(VideoEvent::SetVolume(louder)))
            .shortcut("Down", Message::PlayerEvent(VideoEvent::SetVolume(quieter)));
    }
    view
}
