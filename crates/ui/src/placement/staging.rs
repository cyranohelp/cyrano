use eframe::egui::{Rect, Vec2, pos2, vec2};

use crate::placement::PanelPlacement;
use crate::placement::mascot_pose::MascotPose;
use crate::theme::{PILL_GAP, PILLS_BAND, TAIL_HEIGHT, TAIL_WIDTH};

/// The tail's apex, from the tail's start along the box's edge: its left
/// edge on the box's top or bottom, its top edge on the box's side.
pub(crate) const TAIL_APEX: f32 = 14.0;
/// The tail's left edge, from the box's right edge, at rest: under the perched
/// mascot, on the box's straight top edge whatever its width.
const TAIL_LEFT_AT_REST_FROM_RIGHT: f32 = -160.0;

/// Where the panel's box, its tail and the mascot stand, in the overlay's
/// points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Staging {
    /// The panel's box, without its tail.
    pub(crate) panel_box: Rect,
    pub(crate) tail: Tail,
    pub(crate) mascot_pose: MascotPose,
    /// The rows of the panel's pills, none when it has none, in a band under
    /// the box, or above it when the tail is under it.
    pub(crate) pill_rows: u32,
}

/// The speech bubble's tail, which points at the mascot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tail {
    pub(crate) side: TailSide,
    /// Along the box's edge, from its left or top end to the tail's start.
    pub(crate) offset: f32,
}

/// The box's edge that the tail stands out of: the one towards the mascot.
/// The canvas draws only the top and the bottom ones; the sides let the
/// mascot stand beside a tall panel, level with what he points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TailSide {
    /// The mascot is above the panel.
    Top,
    /// The mascot is below the panel.
    Bottom,
    /// The mascot is left of the panel.
    Left,
    /// The mascot is right of the panel.
    Right,
}

impl Staging {
    /// The panel in the bottom-right corner of `screen`, at the placement's
    /// margins with its pills under it, and the mascot perched on it.
    pub(crate) fn at_rest(panel_size: Vec2, pill_rows: u32, screen: Rect, panel_placement: &PanelPlacement) -> Staging {
        let pills_band = pill_rows as f32 * PILLS_BAND;
        let panel_box = Rect::from_min_size(
            pos2(
                screen.max.x - panel_placement.side_margin - panel_size.x,
                screen.max.y - panel_placement.bottom_margin - pills_band - panel_size.y,
            ),
            panel_size,
        );
        Staging {
            panel_box,
            tail: Tail { side: TailSide::Top, offset: panel_size.x + TAIL_LEFT_AT_REST_FROM_RIGHT },
            mascot_pose: MascotPose::perched(panel_box.right_top()),
            pill_rows,
        }
    }

    /// The panel's window: the box, the tail and the pills' band.
    pub(crate) fn window_rect(&self) -> Rect {
        self.footprint().union(self.tail_rect())
    }

    /// The box and the pills' band, which keep within the placement's
    /// margins.
    pub(crate) fn footprint(&self) -> Rect {
        match self.pills_band() {
            Some(pills_band) => self.panel_box.union(pills_band),
            None => self.panel_box,
        }
    }

    /// The band across the box's width where its pills are: under the box,
    /// or above it when the tail is under it.
    pub(crate) fn pills_band(&self) -> Option<Rect> {
        if self.pill_rows == 0 {
            return None;
        }
        let pills_band = self.pill_rows as f32 * PILLS_BAND;
        let top = match self.tail.side {
            TailSide::Top | TailSide::Left | TailSide::Right => self.panel_box.max.y + PILL_GAP,
            TailSide::Bottom => self.panel_box.min.y - pills_band,
        };
        Some(Rect::from_min_size(pos2(self.panel_box.min.x, top), vec2(self.panel_box.width(), pills_band - PILL_GAP)))
    }

    /// The tail's rectangle: as wide as the tail along a top or bottom edge,
    /// turned upright along a side.
    pub(crate) fn tail_rect(&self) -> Rect {
        let panel_box = self.panel_box;
        let along_top = panel_box.min.y + self.tail.offset;
        let along_left = panel_box.min.x + self.tail.offset;
        match self.tail.side {
            TailSide::Top => {
                Rect::from_min_size(pos2(along_left, panel_box.min.y - TAIL_HEIGHT), vec2(TAIL_WIDTH, TAIL_HEIGHT))
            }
            TailSide::Bottom => Rect::from_min_size(pos2(along_left, panel_box.max.y), vec2(TAIL_WIDTH, TAIL_HEIGHT)),
            TailSide::Left => {
                Rect::from_min_size(pos2(panel_box.min.x - TAIL_HEIGHT, along_top), vec2(TAIL_HEIGHT, TAIL_WIDTH))
            }
            TailSide::Right => Rect::from_min_size(pos2(panel_box.max.x, along_top), vec2(TAIL_HEIGHT, TAIL_WIDTH)),
        }
    }

    /// The staging `progress` of the way from `self` to `other`. The tail
    /// changes side at once.
    pub(crate) fn lerp(&self, other: &Staging, progress: f32) -> Staging {
        let panel_box = Rect::from_min_max(
            self.panel_box.min.lerp(other.panel_box.min, progress),
            self.panel_box.max.lerp(other.panel_box.max, progress),
        );
        let (from_axis, to_axis) = (self.tail.side.along_width(), other.tail.side.along_width());
        // An offset along the box's top means nothing along its side: a tail
        // that turns the corner takes its new offset at once.
        let offset = if from_axis == to_axis {
            self.tail.offset + (other.tail.offset - self.tail.offset) * progress
        } else {
            other.tail.offset
        };
        let edge_length = if to_axis { panel_box.width() } else { panel_box.height() };
        Staging {
            panel_box,
            // On the box's edge, as it grows or shrinks on its way.
            tail: Tail { side: other.tail.side, offset: offset.clamp(0.0, (edge_length - TAIL_WIDTH).max(0.0)) },
            mascot_pose: self.mascot_pose.lerp(&other.mascot_pose, progress),
            pill_rows: other.pill_rows,
        }
    }
}

impl TailSide {
    /// Whether the tail stands along the box's width, on its top or bottom,
    /// rather than along its height, on a side.
    fn along_width(self) -> bool {
        match self {
            TailSide::Top | TailSide::Bottom => true,
            TailSide::Left | TailSide::Right => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, pos2};

    use super::*;

    #[test]
    fn at_rest_the_panel_sits_in_the_bottom_right_corner_at_the_margins() {
        // Setup SUT
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };

        // Exercise
        let staging = Staging::at_rest(
            vec2(500.0, 310.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &panel_placement,
        );

        // Verify
        assert_eq!(staging.panel_box.min, pos2(756.0, 426.0));
    }

    #[test]
    fn at_rest_the_pills_sit_between_the_panel_and_the_bottom_margin() {
        // Setup SUT
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };

        // Exercise
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            1,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &panel_placement,
        );

        // Verify
        assert_eq!(staging.pills_band(), Some(Rect::from_min_max(pos2(756.0, 692.0), pos2(1256.0, 736.0))));
    }

    #[test]
    fn a_tail_on_the_left_side_stands_upright_out_of_the_box_s_left_edge() {
        // Setup SUT
        let staging = Staging {
            panel_box: Rect::from_min_size(pos2(400.0, 100.0), vec2(520.0, 600.0)),
            tail: Tail { side: TailSide::Left, offset: 64.0 },
            mascot_pose: MascotPose::pointing(pos2(100.0, 200.0), -1.0, 0.0),
            pill_rows: 1,
        };

        // Exercise
        let tail_rect = staging.tail_rect();

        // Verify
        assert_eq!(tail_rect, Rect::from_min_max(pos2(372.0, 164.0), pos2(400.0, 204.0)));
    }

    #[test]
    fn a_tail_that_turns_from_the_top_to_a_side_stays_on_the_box_s_edge_on_its_way() {
        // Setup SUT
        let at_rest = Staging {
            panel_box: Rect::from_min_size(pos2(900.0, 500.0), vec2(500.0, 340.0)),
            tail: Tail { side: TailSide::Top, offset: 340.0 },
            mascot_pose: MascotPose::perched(pos2(1400.0, 500.0)),
            pill_rows: 1,
        };
        let beside = Staging {
            panel_box: Rect::from_min_size(pos2(400.0, 100.0), vec2(520.0, 300.0)),
            tail: Tail { side: TailSide::Left, offset: 64.0 },
            mascot_pose: MascotPose::pointing(pos2(100.0, 200.0), -1.0, 0.0),
            pill_rows: 1,
        };

        // Exercise
        let halfway = at_rest.lerp(&beside, 0.5);

        // Verify
        assert_eq!(halfway.tail, Tail { side: TailSide::Left, offset: 64.0 });
    }

    #[test]
    fn a_side_tail_low_on_a_tall_box_keeps_to_the_shorter_box_on_its_way_from_it() {
        // Setup SUT
        let short = Staging {
            panel_box: Rect::from_min_size(pos2(900.0, 500.0), vec2(500.0, 100.0)),
            tail: Tail { side: TailSide::Top, offset: 340.0 },
            mascot_pose: MascotPose::perched(pos2(1400.0, 500.0)),
            pill_rows: 1,
        };
        let tall = Staging {
            panel_box: Rect::from_min_size(pos2(400.0, 100.0), vec2(520.0, 600.0)),
            tail: Tail { side: TailSide::Left, offset: 500.0 },
            mascot_pose: MascotPose::pointing(pos2(100.0, 600.0), -1.0, 0.0),
            pill_rows: 1,
        };

        // Exercise
        let early = short.lerp(&tall, 0.1);

        // Verify
        assert_eq!(early.tail.offset, early.panel_box.height() - TAIL_WIDTH);
    }
}
