use eframe::egui::Rect;

use crate::overlay::paint_target_marks::RING_OUTSET;

/// The ring around `target` on `screen`, in the overlay's points:
/// `RING_OUTSET` outside it, but no further than the screen's edge, so that
/// the ring stays whole on a target at the edge, or cut by it.
pub(crate) fn ring_around(target: Rect, screen: Rect) -> Rect {
    let ring = target.expand(RING_OUTSET);
    Rect::from_min_max(ring.min.max(screen.min), ring.max.min(screen.max))
}

#[cfg(test)]
mod tests {
    use eframe::egui::{pos2, vec2};

    use super::*;

    #[test]
    fn the_ring_stands_outside_a_target_in_the_middle_of_the_screen() {
        // Exercise
        let ring = ring_around(
            Rect::from_min_size(pos2(100.0, 100.0), vec2(80.0, 40.0)),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0)),
        );

        // Verify
        assert_eq!(ring, Rect::from_min_max(pos2(88.0, 88.0), pos2(192.0, 152.0)));
    }

    #[test]
    fn the_ring_keeps_to_the_screen_on_the_edges_that_the_target_touches() {
        // Exercise
        let ring = ring_around(
            Rect::from_min_max(pos2(300.0, 180.0), pos2(1280.0, 800.0)),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0)),
        );

        // Verify
        assert_eq!(ring, Rect::from_min_max(pos2(288.0, 168.0), pos2(1280.0, 800.0)));
    }
}
