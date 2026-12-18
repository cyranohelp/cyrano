use eframe::egui::{Rect, Vec2, vec2};

use crate::placement::PanelPlacement;
use crate::placement::mascot_pose::BODY_HEIGHT;
use crate::placement::staging_at_target::{GRID_STEP, staging_at_target};
use crate::theme::{PILLS_BAND, TAIL_HEIGHT};

/// The share of the screen's height that a panel's box grows to at most.
const TALLEST_SHARE: f32 = 0.8;
/// Between two places tried for the mascot's body while halving, in points:
/// twice the final search's, so that the halving takes a quarter of its
/// time. A place on the coarse grid is one of the fine grid's too.
const COARSE_GRID_STEP: f32 = 2.0 * GRID_STEP;
/// The most that a mascot leans and still counts as level, in radians.
const LEVEL_TILT: f32 = 0.05;
/// The share of the tallest box beside a leaning mascot that the tallest
/// beside a level one must keep to be preferred.
const LEVEL_SHARE: f32 = 0.75;
/// How many halvings find the tallest box: within 6 points of it, at the cost
/// of as many searches for a place, once for each target.
const SEARCH_STEPS: usize = 6;

/// How tall a panel's box as wide as `panel_size`, border included, may grow
/// on `screen` with `pill_rows` rows of pills beside `ring`, the ring around
/// the target, or at rest without one: 80% of the screen's height, or the
/// tallest for which the place that the search finds still is as good as
/// the shortest box's, `panel_size`'s height, in which its indication pages: covering none of the ring, with the mascot level, if
/// the shortest box allows it and that keeps three quarters of the height
/// that a leaning mascot would leave; else covering none of it; else whole
/// on the screen. A longer indication pages, rather than covering what it is
/// about or tilting the mascot for little room.
pub(crate) fn tallest_panel_box_height(
    ring: Option<Rect>,
    panel_size: Vec2,
    pill_rows: u32,
    screen: Rect,
    panel_placement: &PanelPlacement,
) -> f32 {
    let tallest = screen.height() * TALLEST_SHARE;
    // At rest the mascot perches on the panel, within the margins.
    let room_height = screen.height() - panel_placement.top_margin - panel_placement.bottom_margin;
    let tallest_at_rest = tallest.min(room_height - pill_rows as f32 * PILLS_BAND - TAIL_HEIGHT - BODY_HEIGHT);
    let Some(ring) = ring else {
        return tallest_at_rest;
    };
    let (panel_width, shortest_box_height) = (panel_size.x, panel_size.y.min(tallest));
    let placement_quality = |box_height: f32, grid_step: f32| {
        let panel_size = vec2(panel_width, box_height);
        staging_at_target(ring, panel_size, pill_rows, screen, panel_placement, grid_step).map_or(
            PlacementQuality::None,
            |(staging, covered)| match (covered == 0.0, staging.mascot_pose.tilt.abs() <= LEVEL_TILT) {
                (true, true) => PlacementQuality::UncoveredLevel,
                (true, false) => PlacementQuality::Uncovered,
                (false, _) => PlacementQuality::Whole,
            },
        )
    };
    let tallest_of_quality = |wanted_quality: PlacementQuality| {
        let placed = |box_height: f32| placement_quality(box_height, COARSE_GRID_STEP) >= wanted_quality;
        if placed(tallest) {
            return tallest;
        }
        let (mut placed_height, mut unplaced_height) = (shortest_box_height, tallest);
        for _step in 0..SEARCH_STEPS {
            let middle = (placed_height + unplaced_height) / 2.0;
            if placed(middle) {
                placed_height = middle;
            } else {
                unplaced_height = middle;
            }
        }
        placed_height
    };
    // The shortest box's place, which the halving keeps at worst, is found
    // on the final search's grid: the coarse one may miss a narrow place
    // that covers nothing.
    match placement_quality(shortest_box_height, GRID_STEP) {
        PlacementQuality::UncoveredLevel => {
            let tallest_level = tallest_of_quality(PlacementQuality::UncoveredLevel);
            let tallest_uncovered = tallest_of_quality(PlacementQuality::Uncovered);
            if tallest_level >= LEVEL_SHARE * tallest_uncovered { tallest_level } else { tallest_uncovered }
        }
        // Where not even the shortest box finds a place, the panel goes to
        // rest.
        PlacementQuality::None => tallest_at_rest,
        quality @ (PlacementQuality::Whole | PlacementQuality::Uncovered) => tallest_of_quality(quality),
    }
}

/// How good the place is that the search finds for a box, from worst to
/// best.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PlacementQuality {
    None,
    Whole,
    Uncovered,
    UncoveredLevel,
}
