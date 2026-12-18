use eframe::egui::{Pos2, Rect, Vec2, pos2};

use crate::placement::PanelPlacement;
use crate::placement::aimed_pose::aimed_pose;
use crate::placement::mascot_pose::{BODY_HEIGHT, BODY_WIDTH};
use crate::placement::staging::{Staging, TailSide};
use crate::placement::staging_beside::{TailPlace, staging_beside};
use crate::theme::{PILLS_BAND, TAIL_HEIGHT};

/// Between two places tried for the mascot's body, in points, for the place
/// he goes to: on a display of 2560 by 1440 points, a search takes some 5 ms
/// of a modern core, in a release build.
pub(crate) const GRID_STEP: f32 = 20.0;
/// The nose's length on the canvas, arrowhead included: longer or shorter
/// costs a point a point.
const CANVAS_NOSE_LENGTH: f32 = 110.0;
/// What leaning costs, per radian: at the most he leans, about as much as 300
/// points of nose, so that a level nose wins over a steep one.
const TILT_COST: f32 = 300.0;
/// What standing away from the middle of the ring's height costs, per point.
const OFF_MIDDLE_COST: f32 = 0.1;
/// The canvas's preferences: the mascot right of the target, facing left;
/// the panel under him; its tail at the end towards the target, so that the
/// panel stretches away from it, in the order of `TailPlace::ALL`.
const FACING_RIGHT_COST: f32 = 10.0;
const PANEL_ABOVE_COST: f32 = 40.0;
/// The canvas draws no tail on the panel's sides.
const PANEL_BESIDE_COST: f32 = 30.0;
const TAIL_COSTS: [f32; 4] = [0.0, 10.0, 20.0, 40.0];
/// How far inwards a place tried against the room's edge is moved, in
/// points.
const ROUNDING_NUDGE: f32 = 0.5;
/// How far the nose's shaft keeps from the panel and its pills.
const NOSE_CLEARANCE: f32 = 8.0;

/// The mascot pointing at `ring`, the target's ring in the overlay's points,
/// with the panel below or above him as his speech bubble, its tail at his
/// feet or over his head, or beside him, its tail at his back. Of every
/// place on a grid of `grid_step` points over `screen`, it takes
/// the best where he and the panel are whole on `screen`, the panel and its
/// pills within the placement's margins, and his nose clear of the panel:
/// first where they cover the least of the ring, none if they can; then
/// where his nose is nearest the canvas's length, he leans least and stands
/// nearest the middle of the ring's height, as the canvas prefers. Returns
/// it with how much of the ring it covers, in square points, or `None` when
/// the screen has no such place.
pub(crate) fn staging_at_target(
    ring: Rect,
    panel_size: Vec2,
    pill_rows: u32,
    screen: Rect,
    panel_placement: &PanelPlacement,
    grid_step: f32,
) -> Option<(Staging, f32)> {
    let room = Rect::from_min_max(
        pos2(screen.min.x + panel_placement.side_margin, screen.min.y + panel_placement.top_margin),
        pos2(screen.max.x - panel_placement.side_margin, screen.max.y - panel_placement.bottom_margin),
    );
    let columns = (screen.width() / grid_step) as usize;
    let rows = (screen.height() / grid_step) as usize;
    // Beside the grid's rows and columns, where a level mascot stands
    // tightly against the panel, under or over it with its pills against the
    // room's bottom or top, or beside it against the room's right or left
    // edge, which a gap narrower than the grid's step would miss; nudged
    // inwards, so that rounding does not put the panel a hair past the
    // room. And the ring's middle.
    let pills_band = pill_rows as f32 * PILLS_BAND;
    let stacked = TAIL_HEIGHT + BODY_HEIGHT / 2.0;
    let tight_rows = [
        room.max.y - pills_band - panel_size.y - stacked - ROUNDING_NUDGE,
        room.min.y + pills_band + panel_size.y + stacked + ROUNDING_NUDGE,
        ring.center().y,
    ];
    let side_by_side = panel_size.x + TAIL_HEIGHT + BODY_WIDTH / 2.0;
    let tight_columns = [room.max.x - side_by_side - ROUNDING_NUDGE, room.min.x + side_by_side + ROUNDING_NUDGE];
    let row_tops = (0..=rows).map(|row| screen.min.y + row as f32 * grid_step).chain(tight_rows);
    let column_lefts: Vec<f32> =
        (0..=columns).map(|column| screen.min.x + column as f32 * grid_step).chain(tight_columns).collect();
    let mut best: Option<((f32, f32), Staging)> = None;
    for row_top in row_tops {
        for &column_left in &column_lefts {
            let body_centre = pos2(column_left, row_top);
            let Some(mascot_pose) = aimed_pose(body_centre, ring) else {
                continue;
            };
            if !screen.contains_rect(mascot_pose.bounds()) {
                continue;
            }
            // On a side, the panel stands at his back, clear of his nose.
            let back = if mascot_pose.facing < 0.0 { TailSide::Left } else { TailSide::Right };
            for side in [TailSide::Top, TailSide::Bottom, back] {
                for (tail_place, tail_cost) in TailPlace::ALL.into_iter().zip(TAIL_COSTS) {
                    let Some(staging) = staging_beside(mascot_pose, side, tail_place, panel_size, pill_rows, room)
                    else {
                        continue;
                    };
                    if !fits(&staging, screen, room) {
                        continue;
                    }
                    let cost = (covered(&staging, ring), preference_cost(&staging, ring, tail_cost));
                    if best.as_ref().is_none_or(|(best_cost, _)| cost < *best_cost) {
                        best = Some((cost, staging));
                    }
                }
            }
        }
    }
    best.map(|((covered, _), staging)| (staging, covered))
}

/// Whether the panel and its pills keep within `room`, its tail on
/// `screen`, and the mascot's body and nose clear of them.
fn fits(staging: &Staging, screen: Rect, room: Rect) -> bool {
    let footprint = staging.footprint();
    let mascot_pose = &staging.mascot_pose;
    room.contains_rect(footprint)
        && screen.contains_rect(staging.window_rect())
        && !footprint.intersects(mascot_pose.body_bounds())
        && !segment_crosses(footprint.expand(NOSE_CLEARANCE), mascot_pose.nose_base(), mascot_pose.tip)
        && !footprint.intersects(mascot_pose.head_bounds())
}

/// How much of `ring` the panel, its tail and pills and the mascot's body
/// cover, in square points.
fn covered(staging: &Staging, ring: Rect) -> f32 {
    let area = |rect: Rect| {
        let overlap = rect.intersect(ring);
        if overlap.is_positive() { overlap.area() } else { 0.0 }
    };
    // The box with its pills and the tail apart: the window around them
    // both is wider than the tail, and its empty corners cover nothing.
    area(staging.footprint()) + area(staging.tail_rect()) + area(staging.mascot_pose.body_bounds())
}

/// How far `staging` is from what the canvas prefers, beyond covering the
/// ring, in points.
fn preference_cost(staging: &Staging, ring: Rect, tail_cost: f32) -> f32 {
    let mascot_pose = &staging.mascot_pose;
    let facing_cost = if mascot_pose.facing > 0.0 { FACING_RIGHT_COST } else { 0.0 };
    let side_cost = match staging.tail.side {
        TailSide::Top => 0.0,
        TailSide::Bottom => PANEL_ABOVE_COST,
        TailSide::Left | TailSide::Right => PANEL_BESIDE_COST,
    };
    (mascot_pose.nose_length() - CANVAS_NOSE_LENGTH).abs()
        + mascot_pose.tilt.abs() * TILT_COST
        + (mascot_pose.body_centre().y - ring.center().y).abs() * OFF_MIDDLE_COST
        + facing_cost
        + side_cost
        + tail_cost
}

/// Whether the segment from `from` to `to` crosses `rect`.
fn segment_crosses(rect: Rect, from: Pos2, to: Pos2) -> bool {
    // Liang and Barsky's clipping: the segment's share inside each slab of
    // the rectangle, which overlap if it crosses it.
    let delta = to - from;
    let (mut entering, mut leaving) = (0.0_f32, 1.0_f32);
    for (start, step, low, high) in
        [(from.x, delta.x, rect.min.x, rect.max.x), (from.y, delta.y, rect.min.y, rect.max.y)]
    {
        if step == 0.0 {
            if start < low || start > high {
                return false;
            }
            continue;
        }
        let (first, second) = ((low - start) / step, (high - start) / step);
        entering = entering.max(first.min(second));
        leaving = leaving.min(first.max(second));
    }
    entering <= leaving
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, vec2};

    use super::*;

    #[test]
    fn with_room_on_the_right_the_mascot_stands_there_facing_left() {
        // Setup SUT
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };

        // Exercise
        let (staging, _) = staging_at_target(
            Rect::from_min_size(pos2(14.0, 230.0), vec2(124.0, 116.0)),
            vec2(500.0, 294.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &panel_placement,
            GRID_STEP,
        )
        .unwrap();

        // Verify
        assert_eq!(staging.mascot_pose.facing, -1.0);
    }

    #[test]
    fn near_the_right_edge_the_mascot_stands_on_the_left_facing_right() {
        // Setup SUT
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };

        // Exercise
        let (staging, _) = staging_at_target(
            Rect::from_min_size(pos2(1180.0, 100.0), vec2(80.0, 60.0)),
            vec2(500.0, 294.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &panel_placement,
            GRID_STEP,
        )
        .unwrap();

        // Verify
        assert_eq!(staging.mascot_pose.facing, 1.0);
    }

    #[test]
    fn near_the_bottom_edge_the_panel_does_not_go_under_the_mascot() {
        // Setup SUT
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };

        // Exercise
        let (staging, _) = staging_at_target(
            Rect::from_min_size(pos2(300.0, 640.0), vec2(120.0, 60.0)),
            vec2(500.0, 294.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &panel_placement,
            GRID_STEP,
        )
        .unwrap();

        // Verify
        assert_ne!(staging.tail.side, TailSide::Top);
    }

    #[test]
    fn neither_the_panel_nor_the_mascot_covers_a_target_in_the_middle_of_the_screen() {
        // Setup SUT
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };

        // Exercise
        let ring = Rect::from_min_size(pos2(560.0, 340.0), vec2(160.0, 80.0));
        let (staging, _) = staging_at_target(
            ring,
            vec2(500.0, 294.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &panel_placement,
            GRID_STEP,
        )
        .unwrap();

        // Verify
        assert_eq!(covered(&staging, ring), 0.0);
    }

    #[test]
    fn a_panel_too_tall_for_the_room_beside_a_large_area_stays_whole_on_the_screen_over_it() {
        // Setup SUT
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0));

        // Exercise
        let (staging, _) = staging_at_target(
            Rect::from_min_max(pos2(28.0, 48.0), pos2(1412.0, 872.0)),
            vec2(520.0, 420.0),
            1,
            screen,
            &panel_placement,
            GRID_STEP,
        )
        .unwrap();

        // Verify
        let room = Rect::from_min_max(pos2(24.0, 24.0), pos2(1416.0, 836.0));
        assert!(room.contains_rect(staging.footprint()) && screen.contains_rect(staging.mascot_pose.bounds()));
    }

    #[test]
    fn the_nose_crossing_the_panel_is_found() {
        // Exercise and verify
        assert!(segment_crosses(
            Rect::from_min_max(pos2(100.0, 100.0), pos2(200.0, 200.0)),
            pos2(50.0, 150.0),
            pos2(250.0, 160.0)
        ));
    }
}
