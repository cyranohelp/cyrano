use eframe::egui::Rect;

use crate::overlay::mascot_distance_field::OVAL_OUTSET;
use crate::placement::{MascotPose, Staging, TailSide};

/// What the backdrop's shape depends on: the panel's box, its pills, its tail
/// and the mascot's pose, in the overlay's points.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BackdropShape {
    pub(crate) panel_box: Rect,
    /// Each rounded by half its height. Their widths follow their labels, in
    /// the user's language.
    pub(crate) pill_rects: Vec<Rect>,
    pub(crate) tail_rect: Rect,
    pub(crate) tail_side: TailSide,
    pub(crate) mascot_pose: MascotPose,
}

impl BackdropShape {
    /// The shape of `staging`, whose pills are at `pill_rects`.
    pub(crate) fn of(staging: &Staging, pill_rects: Vec<Rect>) -> BackdropShape {
        BackdropShape {
            panel_box: staging.panel_box,
            pill_rects,
            tail_rect: staging.tail_rect(),
            tail_side: staging.tail.side,
            mascot_pose: staging.mascot_pose,
        }
    }

    /// The rectangle around the panel, its pills, its tail and the mascot,
    /// with the oval around his head.
    pub(crate) fn bounds(&self) -> Rect {
        self.pill_rects
            .iter()
            .fold(self.panel_box, |bounds, pill_rect| bounds.union(*pill_rect))
            .union(self.tail_rect)
            .union(self.mascot_pose.bounds().expand(OVAL_OUTSET))
    }
}
