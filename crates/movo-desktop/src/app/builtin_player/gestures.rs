use super::super::MovoApp;
use crate::message::Message;
use crate::playback::builtin::{
    ActiveStageDrag, BRIGHTNESS_REFRESH_COOLDOWN, BuiltinPlayerSession, CONTROLS_HIDE_DELAY,
    DOUBLE_TAP_SUPPRESS_WINDOW, GESTURE_HUD_HIDE_DELAY, GestureHud, PlayerMode, PlayerStage,
    StageGestureKind, drag_adjusted_level, gesture_kind_for_x,
};
use meridian_toolkit::{Drag, DragPhase, Finger};
use std::time::Instant;

impl MovoApp {
    pub(super) fn reveal_player_controls(&mut self) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        maybe_refresh_brightness(session);
        let was_hidden = !session.controls_visible;
        session.controls_visible = true;
        schedule_controls_autohide(&self.sender, session);
        was_hidden
    }

    pub(super) fn toggle_player_controls(&mut self) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        if session
            .suppress_tap_until
            .take()
            .is_some_and(|until| Instant::now() <= until)
        {
            return false;
        }
        if session.controls_visible && session.should_autohide() {
            session.hide_gen = session.hide_gen.wrapping_add(1);
            session.hide_timer = None;
            session.controls_visible = false;
            return true;
        }
        self.reveal_player_controls()
    }

    pub(super) fn on_player_stage_double_tap(&mut self) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        let next_fullscreen = !session.fullscreen;
        session.suppress_tap_until = Some(Instant::now() + DOUBLE_TAP_SUPPRESS_WINDOW);
        self.set_player_fullscreen(next_fullscreen)
    }

    pub(super) fn on_player_brightness_synced(&mut self, level: Option<f32>) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        session.brightness_level = level;
        if level.is_none() {
            session.brightness = None;
        }
        false
    }

    pub(super) fn hide_player_gesture_hud(&mut self, generation: u64) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        if session.hud_gen != generation || session.active_drag.is_some() {
            return false;
        }
        session.hud_timer = None;
        session.gesture_hud.take().is_some()
    }

    pub(super) fn on_player_stage_drag(&mut self, drag: Drag) -> bool {
        if !matches!(drag.finger, Finger::Touch(_)) {
            return false;
        }
        match drag.phase {
            DragPhase::Began => self.begin_stage_drag(drag),
            DragPhase::Moved => self.update_stage_drag(drag.dy),
            DragPhase::Ended | DragPhase::Refused => self.end_stage_drag(),
        }
    }

    fn begin_stage_drag(&mut self, drag: Drag) -> bool {
        let window_size = self.window_size;
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        let (stage_width, stage_height) = stage_size_for(session, window_size);
        let kind = gesture_kind_for_x(drag.x - drag.dx, stage_width);
        let Some(start_level) = initial_gesture_level(session, kind) else {
            return false;
        };
        session.hud_timer = None;
        session.hud_gen = session.hud_gen.wrapping_add(1);
        session.active_drag = Some(ActiveStageDrag {
            kind,
            start_level,
            last_applied: start_level,
        });
        apply_stage_drag_delta(session, drag.dy, stage_height, true)
    }

    fn update_stage_drag(&mut self, dy: f32) -> bool {
        let window_size = self.window_size;
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        let (_, stage_height) = stage_size_for(session, window_size);
        apply_stage_drag_delta(session, dy, stage_height, false)
    }

    fn end_stage_drag(&mut self) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        let Some(active) = session.active_drag.take() else {
            return false;
        };
        if active.kind == StageGestureKind::Brightness
            && let Some(brightness) = &session.brightness
        {
            brightness.request_refresh();
            session.last_brightness_refresh = Some(Instant::now());
        }
        session.hud_gen = session.hud_gen.wrapping_add(1);
        let generation = session.hud_gen;
        session.hud_timer = Some(self.sender.after(
            GESTURE_HUD_HIDE_DELAY,
            Message::PlayerHideGestureHud(generation),
        ));
        false
    }

    pub(super) fn hide_player_controls(&mut self, generation: u64) -> bool {
        let Some(session) = self.player.as_mut() else {
            return false;
        };
        if session.hide_gen != generation || !session.should_autohide() {
            return false;
        }
        session.hide_timer = None;
        if !session.controls_visible {
            return false;
        }
        session.controls_visible = false;
        true
    }
}

fn stage_size_for(session: &BuiltinPlayerSession, window_size: (f32, f32)) -> (f32, f32) {
    match session.mode {
        PlayerMode::Detached => session.detached_size,
        PlayerMode::Modal | PlayerMode::Mini => window_size,
    }
}

fn initial_gesture_level(session: &BuiltinPlayerSession, kind: StageGestureKind) -> Option<f32> {
    match kind {
        StageGestureKind::Volume => match &session.stage {
            PlayerStage::Ready { state, .. } if state.error.is_none() => {
                Some(if state.muted { 0.0 } else { state.volume })
            }
            _ => None,
        },
        StageGestureKind::Brightness => session.brightness_level,
    }
}

fn apply_stage_drag_delta(
    session: &mut BuiltinPlayerSession,
    dy: f32,
    stage_height: f32,
    force_hud: bool,
) -> bool {
    let Some(active) = session.active_drag.as_mut() else {
        return false;
    };
    let kind = active.kind;
    let next = drag_adjusted_level(active.start_level, dy, stage_height, kind);
    let moved = (next - active.last_applied).abs() >= 0.004;
    if !moved && !force_hud {
        return false;
    }
    if moved {
        active.last_applied = next;
    }
    let level = active.last_applied;
    match kind {
        StageGestureKind::Volume => {
            if let PlayerStage::Ready { player, state } = &mut session.stage {
                if moved {
                    if state.muted && level > 0.0 {
                        player.set_muted(false);
                    }
                    player.set_volume(level);
                    **state = player.state();
                }
            } else {
                return false;
            }
        }
        StageGestureKind::Brightness => {
            if moved {
                if let Some(brightness) = &session.brightness {
                    brightness.set(level);
                }
                session.brightness_level = Some(level);
            }
        }
    }
    session.gesture_hud = Some(GestureHud { kind, level });
    true
}

fn maybe_refresh_brightness(session: &mut BuiltinPlayerSession) {
    if session.active_drag.is_some() {
        return;
    }
    let due = session
        .last_brightness_refresh
        .is_none_or(|prev| prev.elapsed() >= BRIGHTNESS_REFRESH_COOLDOWN);
    if due && let Some(brightness) = &session.brightness {
        brightness.request_refresh();
        session.last_brightness_refresh = Some(Instant::now());
    }
}

pub(super) fn schedule_controls_autohide(
    sender: &meridian_toolkit::Sender<Message>,
    session: &mut BuiltinPlayerSession,
) {
    session.hide_gen = session.hide_gen.wrapping_add(1);
    if session.should_autohide() {
        let generation = session.hide_gen;
        session.hide_timer =
            Some(sender.after(CONTROLS_HIDE_DELAY, Message::PlayerHideControls(generation)));
    } else {
        session.hide_timer = None;
    }
}

pub(super) fn sync_controls_visibility(
    sender: &meridian_toolkit::Sender<Message>,
    session: &mut BuiltinPlayerSession,
) -> bool {
    if session.should_autohide() {
        if session.controls_visible && session.hide_timer.is_none() {
            schedule_controls_autohide(sender, session);
        }
        false
    } else {
        session.hide_timer = None;
        let was_hidden = !session.controls_visible;
        session.controls_visible = true;
        was_hidden
    }
}
