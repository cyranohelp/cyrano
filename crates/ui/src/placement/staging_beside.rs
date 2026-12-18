use eframe::egui::{Rect, Vec2, pos2};

use crate::placement::mascot_pose::MascotPose;
use crate::placement::staging::{Staging, TAIL_APEX, Tail, TailSide};
use crate::theme::{BAND_HEIGHT, BORDER_WIDTH, PILLS_BAND, TAIL_HEIGHT, TAIL_WIDTH};

/// The tail's start, from the box's end towards the target, when the panel
/// stretches away from it.
const TAIL_INSET: f32 = 64.0;
/// The tail keeps this far from the box's corners.
const TAIL_MARGIN: f32 = 24.0;
/// A tail on a side keeps this far below the box's top: under the red band
/// across the top of a likely scam's box and the curve where the tail's
/// outline leaves the border, so that the black tail never straddles the
/// band. Every side tail keeps it, which keeps the rule simple.
const SIDE_TAIL_LOWEST_OFFSET: f32 = BORDER_WIDTH + BAND_HEIGHT + 12.0;

/// Where along its edge the tail may stand, as the search tries them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TailPlace {
    /// Near the box's end towards the target, so that the panel stretches
    /// away from it; on a side, near the box's top.
    Inset,
    /// Right at that end, so that a nose that passes beside the panel
    /// clears it.
    AtEnd,
    Middle,
    /// Near the other end.
    FarEnd,
}

impl TailPlace {
    pub(crate) const ALL: [TailPlace; 4] = [TailPlace::Inset, TailPlace::AtEnd, TailPlace::Middle, TailPlace::FarEnd];

    /// The tail's start from the edge's left or top end, on an edge `length`
    /// long, `inset` and `at_end` measured from the end it prefers.
    fn offset(self, length: f32, from_start: bool) -> f32 {
        let from_end = |distance: f32| if from_start { distance } else { length - TAIL_WIDTH - distance };
        match self {
            TailPlace::Inset => from_end(TAIL_INSET),
            TailPlace::AtEnd => from_end(TAIL_MARGIN),
            TailPlace::Middle => (length - TAIL_WIDTH) / 2.0,
            TailPlace::FarEnd => length - TAIL_WIDTH - from_end(TAIL_INSET),
        }
    }
}

/// The panel beside `mascot_pose` on `side`, its tail at his body, at
/// `tail_place` along its edge: under him or over him, the panel kept within
/// `room`'s sides; or, on a side, at his back, the panel kept within `room`'s
/// top and bottom with its pills. `None` when the panel cannot reach him so.
pub(crate) fn staging_beside(
    mascot_pose: MascotPose,
    side: TailSide,
    tail_place: TailPlace,
    panel_size: Vec2,
    pill_rows: u32,
    room: Rect,
) -> Option<Staging> {
    let body_bounds = mascot_pose.body_bounds();
    let body_centre = mascot_pose.body_centre();
    let (edge_length, apex) = match side {
        TailSide::Top | TailSide::Bottom => (panel_size.x, body_centre.x),
        TailSide::Left | TailSide::Right => (panel_size.y, body_centre.y),
    };
    // Along the top or the bottom, the end towards the target is where his
    // nose points; along a side, the top.
    let from_start = match side {
        TailSide::Top | TailSide::Bottom => mascot_pose.facing < 0.0,
        TailSide::Left | TailSide::Right => true,
    };
    let wanted_offset = tail_place.offset(edge_length, from_start);
    let (lowest_start, highest_start) = match side {
        TailSide::Top | TailSide::Bottom => (room.min.x, room.max.x - panel_size.x),
        TailSide::Left | TailSide::Right => (room.min.y, room.max.y - pill_rows as f32 * PILLS_BAND - panel_size.y),
    };
    // A panel larger than the room starts at its start, and fails to fit.
    let start = (apex - TAIL_APEX - wanted_offset).clamp(lowest_start, highest_start.max(lowest_start));
    let offset = apex - TAIL_APEX - start;
    let lowest_offset = match side {
        TailSide::Top | TailSide::Bottom => TAIL_MARGIN,
        TailSide::Left | TailSide::Right => SIDE_TAIL_LOWEST_OFFSET,
    };
    if !(lowest_offset..=edge_length - TAIL_WIDTH - TAIL_MARGIN).contains(&offset) {
        return None;
    }
    let min = match side {
        TailSide::Top => pos2(start, body_bounds.max.y + TAIL_HEIGHT),
        TailSide::Bottom => pos2(start, body_bounds.min.y - TAIL_HEIGHT - panel_size.y),
        TailSide::Left => pos2(body_bounds.max.x + TAIL_HEIGHT, start),
        TailSide::Right => pos2(body_bounds.min.x - TAIL_HEIGHT - panel_size.x, start),
    };
    Some(Staging {
        panel_box: Rect::from_min_size(min, panel_size),
        tail: Tail { side, offset },
        mascot_pose,
        pill_rows,
    })
}
