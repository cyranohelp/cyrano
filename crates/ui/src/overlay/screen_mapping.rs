use cyrano_ai_support_session::{PixelPoint, PixelRect};
use eframe::egui::{Pos2, Rect, pos2, vec2};

/// Converts the screenshot's pixels to the overlay's points and back.
///
/// The screenshot covers the primary display, whose top-left corner is the
/// origin of global points, and has one pixel per pixel of the display's own,
/// however it was taken: the pointer observer measures in them too.
pub(crate) struct ScreenMapping {
    /// The overlay's top-left corner, in global points.
    pub(crate) overlay_origin: Pos2,
    /// The display's own pixels per point of the overlay.
    pub(crate) display_pixels_per_point: f32,
}

impl ScreenMapping {
    pub(crate) fn point(&self, pixel_point: PixelPoint) -> Pos2 {
        pos2(pixel_point.x as f32, pixel_point.y as f32) / self.display_pixels_per_point - self.overlay_origin.to_vec2()
    }

    pub(crate) fn rect(&self, pixel_rect: PixelRect) -> Rect {
        let min = self.point(PixelPoint { x: pixel_rect.x, y: pixel_rect.y });
        Rect::from_min_size(
            min,
            vec2(pixel_rect.width as f32, pixel_rect.height as f32) / self.display_pixels_per_point,
        )
    }

    /// The pixels of the screenshot that a rectangle in global points covers.
    pub(crate) fn pixel_rect_of_global(&self, global_rect: Rect) -> PixelRect {
        PixelRect {
            x: f64::from(global_rect.min.x * self.display_pixels_per_point),
            y: f64::from(global_rect.min.y * self.display_pixels_per_point),
            width: f64::from(global_rect.width() * self.display_pixels_per_point),
            height: f64::from(global_rect.height() * self.display_pixels_per_point),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_on_a_retina_display_is_drawn_at_half_its_pixel_coordinates() {
        // Setup SUT
        let screen_mapping = ScreenMapping { overlay_origin: pos2(0.0, 0.0), display_pixels_per_point: 2.0 };

        // Exercise
        let rect = screen_mapping.rect(PixelRect { x: 568.0, y: 212.0, width: 348.0, height: 120.0 });

        // Verify
        assert_eq!(rect, Rect::from_min_size(pos2(284.0, 106.0), vec2(174.0, 60.0)));
    }

    #[test]
    fn a_target_is_drawn_relative_to_where_the_overlay_actually_is() {
        // Setup SUT
        let screen_mapping = ScreenMapping { overlay_origin: pos2(0.0, 25.0), display_pixels_per_point: 1.0 };

        // Exercise
        let point = screen_mapping.point(PixelPoint { x: 100.0, y: 100.0 });

        // Verify
        assert_eq!(point, pos2(100.0, 75.0));
    }

    #[test]
    fn the_panel_area_is_given_in_screenshot_pixels() {
        // Setup SUT
        let screen_mapping = ScreenMapping { overlay_origin: pos2(0.0, 0.0), display_pixels_per_point: 2.0 };

        // Exercise
        let pixel_rect =
            screen_mapping.pixel_rect_of_global(Rect::from_min_size(pos2(816.0, 536.0), vec2(440.0, 200.0)));

        // Verify
        assert_eq!(pixel_rect, PixelRect { x: 1632.0, y: 1072.0, width: 880.0, height: 400.0 });
    }
}
