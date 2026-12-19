use cyrano_ai_support_session::{Phase, RemoteSupportSessionPhase};
use eframe::egui::{Context, Id, Painter, Rect};

use crate::caution_look::CautionLook;
use crate::overlay::marked_target::marked_target;
use crate::overlay::paint_target_marks::paint_target_marks;
use crate::overlay::screen_mapping::ScreenMapping;
use crate::theme::LOOKING_DIMMING;

/// How long each effect takes to fade in or out, in seconds.
const DIMMING_FADE: f32 = 0.4;
const GLOW_FADE: f32 = 0.5;
const BACKDROP_FADE: f32 = 0.4;

/// How strongly the overlay's effects show now, from 0 to 1, as they fade.
pub(crate) struct OverlayEffects {
    /// The whole screen, dimmed while the desktop app looks at it.
    pub(crate) dimming: f32,
    /// The light from the mascot's eye, which blinks, while the desktop app
    /// looks at the screen.
    pub(crate) glow: f32,
    /// The backdrop behind the mascot and his panel, which sets them apart
    /// where nothing else dims the screen.
    pub(crate) backdrop: f32,
}

impl OverlayEffects {
    /// The effects now, as they fade towards their strength in `phase`.
    pub(crate) fn fading_towards(context: &Context, phase: &Phase) -> OverlayEffects {
        let aimed_effects = OverlayEffects::of(phase);
        let fade = |name: &str, aimed: f32, duration: f32| {
            context.animate_value_with_time(Id::unique(("overlay-effect", name)), aimed, duration)
        };
        OverlayEffects {
            dimming: fade("dimming", aimed_effects.dimming, DIMMING_FADE),
            glow: fade("glow", aimed_effects.glow, GLOW_FADE),
            backdrop: fade("backdrop", aimed_effects.backdrop, BACKDROP_FADE),
        }
    }

    /// The effects' full strength in `phase`. The backdrop gives way to the
    /// dimming, and to a target's.
    fn of(phase: &Phase) -> OverlayEffects {
        match phase {
            Phase::Looking { .. } => OverlayEffects { dimming: 1.0, glow: 1.0, backdrop: 0.0 },
            Phase::Checking { .. } => OverlayEffects { dimming: 0.0, glow: 1.0, backdrop: 1.0 },
            Phase::ClickStep { .. }
            | Phase::Indication { .. }
            | Phase::RemoteSupportSession {
                remote_support_session_phase: RemoteSupportSessionPhase::Connected { pointer: Some(_), .. },
                ..
            } => OverlayEffects { dimming: 0.0, glow: 0.0, backdrop: 0.0 },
            Phase::RemoteSupportSession {
                remote_support_session_phase:
                    RemoteSupportSessionPhase::Connected { pointer: None, .. }
                    | RemoteSupportSessionPhase::Connecting { .. }
                    | RemoteSupportSessionPhase::NotConnected
                    | RemoteSupportSessionPhase::Ended,
                ..
            }
            | Phase::Idle
            | Phase::Hidden
            | Phase::Listening { .. }
            | Phase::Transcribing
            | Phase::NotHeard
            | Phase::ManualStep { .. }
            | Phase::Done { .. }
            | Phase::CannotHelp
            | Phase::HelperCall { .. }
            | Phase::MissedCall { .. }
            | Phase::UpdateOffer
            | Phase::Problem { .. } => OverlayEffects { dimming: 0.0, glow: 0.0, backdrop: 1.0 },
        }
    }
}

/// Paints the overlay for `phase` on `screen`, the primary display's rectangle
/// in the overlay, dimmed as `overlay_effects` says. The light from the mascot's eye and the
/// mascot are painted over it.
pub(crate) fn paint_overlay(
    painter: &Painter,
    screen: Rect,
    phase: &Phase,
    screen_mapping: &ScreenMapping,
    overlay_effects: &OverlayEffects,
) {
    if overlay_effects.dimming > 0.0 {
        painter.rect_filled(screen, 0, LOOKING_DIMMING.gamma_multiply(overlay_effects.dimming));
    }
    if let Some(target) = marked_target(phase, screen_mapping) {
        paint_target_marks(painter, screen, target, CautionLook::of_phase(phase));
    }
}
