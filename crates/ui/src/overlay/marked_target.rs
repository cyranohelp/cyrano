use cyrano_ai_support_session::{Phase, RemoteSupportSessionPhase};
use eframe::egui::{Rect, Vec2};

use crate::overlay::paint_target_marks::RING_OUTSET;
use crate::overlay::screen_mapping::ScreenMapping;

/// How wide the ring around the helper's pointer is at least, in points: the
/// canvas's ring around a spot, where the helper clicked.
const POINTER_RING_SIZE: f32 = 42.0;

/// What the overlay rings in `phase`, in its points: the target of a click
/// step or an indication, or where the helper points during a remote support
/// session. The mascot points at it, with the panel as his speech bubble.
pub(crate) fn marked_target(phase: &Phase, screen_mapping: &ScreenMapping) -> Option<Rect> {
    match phase {
        Phase::ClickStep { step, .. } => Some(screen_mapping.rect(step.target)),
        Phase::Indication { indication, .. } => Some(screen_mapping.rect(indication.target)),
        // The helper drew a rectangle, or clicked a spot: the ring is drawn
        // around it, grown to a small square if it is smaller.
        Phase::RemoteSupportSession {
            remote_support_session_phase: RemoteSupportSessionPhase::Connected { pointer: Some(pointer), .. },
            ..
        } => {
            let pointer_rect = screen_mapping.rect(*pointer);
            let smallest_size = Vec2::splat(POINTER_RING_SIZE - 2.0 * RING_OUTSET);
            Some(Rect::from_center_size(pointer_rect.center(), pointer_rect.size().max(smallest_size)))
        }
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
        | Phase::Looking { .. }
        | Phase::Checking { .. }
        | Phase::ManualStep { .. }
        | Phase::Done { .. }
        | Phase::CannotHelp
        | Phase::HelperCall { .. }
        | Phase::MissedCall { .. }
        | Phase::UpdateOffer
        | Phase::Problem { .. } => None,
    }
}
