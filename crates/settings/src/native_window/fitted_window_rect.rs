use eframe::egui::{Rect, Vec2};

/// Where a window of `inner_size` opens in `work_area`, both in points: in
/// its middle, and no larger than it, so that no part of the window opens
/// under the taskbar or off the display.
pub(crate) fn fitted_window_rect(inner_size: Vec2, work_area: Rect) -> Rect {
    let size = inner_size.min(work_area.size()).floor();
    Rect::from_min_size((work_area.center() - size / 2.0).round(), size)
}

#[cfg(test)]
mod tests {
    use eframe::egui::{pos2, vec2};

    use super::*;

    #[test]
    fn a_window_smaller_than_the_work_area_opens_in_its_middle() {
        // Exercise
        let window_rect =
            fitted_window_rect(vec2(920.0, 700.0), Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1032.0)));

        // Verify
        assert_eq!(window_rect, Rect::from_min_size(pos2(500.0, 166.0), vec2(920.0, 700.0)));
    }

    #[test]
    fn a_window_taller_than_the_work_area_shrinks_to_its_height() {
        // Exercise
        let window_rect =
            fitted_window_rect(vec2(920.0, 700.0), Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 672.0)));

        // Verify
        assert_eq!(window_rect, Rect::from_min_size(pos2(180.0, 0.0), vec2(920.0, 672.0)));
    }

    #[test]
    fn a_window_opens_in_a_work_area_that_does_not_start_at_the_origin() {
        // Exercise
        let window_rect =
            fitted_window_rect(vec2(640.0, 600.0), Rect::from_min_size(pos2(0.0, 48.0), vec2(1280.0, 672.0)));

        // Verify
        assert_eq!(window_rect, Rect::from_min_size(pos2(320.0, 84.0), vec2(640.0, 600.0)));
    }
}
