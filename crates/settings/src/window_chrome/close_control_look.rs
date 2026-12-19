use std::f32::consts::FRAC_1_SQRT_2;

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, Vec2, vec2};

use crate::window_chrome::close_control_state::CloseControlState;

/// macOS's traffic lights: three circles in the window's top left corner.
const LIGHT_SIZE: f32 = 12.0;
const LIGHT_GAP: f32 = 8.0;
/// From the window's top and left edges to the first light's.
const LIGHTS_INSET: f32 = 14.0;
const LIGHT_BORDER_WIDTH: f32 = 0.5;
/// The close light's cross: its arms reach this far from the centre along
/// each axis, round caps included.
const LIGHT_CROSS_REACH: f32 = 2.2 + 0.55 * FRAC_1_SQRT_2;
const LIGHT_CROSS_WIDTH: f32 = 1.1;
const CLOSE_LIGHT_FILL: Color32 = Color32::from_rgb(0xFF, 0x5F, 0x57);
const CLOSE_LIGHT_BORDER: Color32 = Color32::from_rgb(0xE2, 0x46, 0x3F);
const CLOSE_LIGHT_CROSS: Color32 = Color32::from_rgb(0x7A, 0x1A, 0x12);
const PRESSED_CLOSE_LIGHT_FILL: Color32 = Color32::from_rgb(0xD9, 0x47, 0x3F);
const PRESSED_CLOSE_LIGHT_BORDER: Color32 = Color32::from_rgb(0xB8, 0x35, 0x2E);
const PRESSED_CLOSE_LIGHT_CROSS: Color32 = Color32::from_rgb(0x5A, 0x11, 0x0C);
/// A light that does nothing, or any light of a window in the background.
const GREY_LIGHT_FILL: Color32 = Color32::from_rgb(0x4A, 0x4D, 0x52);
const GREY_LIGHT_BORDER: Color32 = Color32::from_rgb(0x3E, 0x41, 0x46);

/// XFCE's close button, as Xubuntu's Greybird theme draws it, in the
/// window's top right corner.
const XFCE_BUTTON_SIZE: f32 = 24.0;
/// From the window's top and right edges to the button's.
const XFCE_BUTTON_INSET: f32 = 8.0;
const XFCE_BUTTON_RADIUS: u8 = 4;
/// The button's cross: its arms reach this far from the centre along each
/// axis, square caps included.
const XFCE_CROSS_REACH: f32 = 4.0 + FRAC_1_SQRT_2;
const XFCE_CROSS_WIDTH: f32 = 2.0;
const XFCE_CROSS: Color32 = Color32::from_rgb(0xC8, 0xCC, 0xD2);
const INACTIVE_XFCE_CROSS: Color32 = Color32::from_rgb(0x6E, 0x73, 0x7A);
const HOVERED_XFCE_BUTTON_FILL: Color32 = Color32::from_rgb(0xD9, 0x47, 0x3F);
const PRESSED_XFCE_BUTTON_FILL: Color32 = Color32::from_rgb(0xA8, 0x32, 0x2C);

/// Windows 11's close button, flush with the window's top right corner,
/// whose rounding Windows clips it with.
const WINDOWS_BUTTON_SIZE: Vec2 = vec2(46.0, 32.0);
/// The button's thin cross, ten points wide: its arms reach this far from
/// the centre along each axis.
const WINDOWS_CROSS_REACH: f32 = 4.5;
const WINDOWS_CROSS_WIDTH: f32 = 1.0;
const WINDOWS_CROSS: Color32 = Color32::WHITE;
const INACTIVE_WINDOWS_CROSS: Color32 = Color32::from_rgb(0x7A, 0x7D, 0x82);
const PRESSED_WINDOWS_CROSS: Color32 = Color32::from_rgb(0xD8, 0xD9, 0xDA);
const HOVERED_WINDOWS_BUTTON_FILL: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);
const PRESSED_WINDOWS_BUTTON_FILL: Color32 = Color32::from_rgb(0xB0, 0x29, 0x1C);

/// The system whose window controls the close control looks like. A window
/// without a title bar draws its own, in their place: undecorated, it cannot
/// minimise or zoom, so closing is all they offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CloseControlLook {
    /// Traffic lights in the top left corner: minimise and zoom greyed, as
    /// macOS shows controls a window cannot use, rather than hidden.
    Macos,
    /// A close button in the top right corner.
    Xfce,
    /// A close button flush with the top right corner.
    Windows,
}

impl CloseControlLook {
    /// The look of the system the window runs on, the only Linux desktop
    /// being XFCE.
    pub(crate) const OF_SYSTEM: Self = if cfg!(target_os = "macos") {
        CloseControlLook::Macos
    } else if cfg!(target_os = "windows") {
        CloseControlLook::Windows
    } else {
        CloseControlLook::Xfce
    };

    /// From the window's edge on the control's side, left or right, to the
    /// far edge of the controls: what lies beside them starts beyond.
    pub(crate) const fn extent_from_edge(self) -> f32 {
        match self {
            CloseControlLook::Macos => LIGHTS_INSET + 3.0 * LIGHT_SIZE + 2.0 * LIGHT_GAP,
            CloseControlLook::Xfce => XFCE_BUTTON_INSET + XFCE_BUTTON_SIZE,
            CloseControlLook::Windows => WINDOWS_BUTTON_SIZE.x,
        }
    }

    /// Where the close control is in `window_rect`.
    pub(crate) fn close_rect(self, window_rect: Rect) -> Rect {
        match self {
            CloseControlLook::Macos => {
                Rect::from_min_size(window_rect.left_top() + Vec2::splat(LIGHTS_INSET), Vec2::splat(LIGHT_SIZE))
            }
            CloseControlLook::Xfce => Rect::from_min_size(
                window_rect.right_top() + vec2(-XFCE_BUTTON_INSET - XFCE_BUTTON_SIZE, XFCE_BUTTON_INSET),
                Vec2::splat(XFCE_BUTTON_SIZE),
            ),
            CloseControlLook::Windows => {
                Rect::from_min_size(window_rect.right_top() - vec2(WINDOWS_BUTTON_SIZE.x, 0.0), WINDOWS_BUTTON_SIZE)
            }
        }
    }

    /// Where the pointer shows the close control's cross: over any of the
    /// traffic lights, as on macOS.
    pub(crate) fn hover_rect(self, window_rect: Rect) -> Rect {
        match self {
            CloseControlLook::Macos => Rect::from_min_size(
                window_rect.left_top() + Vec2::splat(LIGHTS_INSET),
                vec2(self.extent_from_edge() - LIGHTS_INSET, LIGHT_SIZE),
            ),
            CloseControlLook::Xfce | CloseControlLook::Windows => self.close_rect(window_rect),
        }
    }

    /// The corners of the close control, which its focus ring follows.
    pub(crate) const fn corner_radius(self) -> u8 {
        match self {
            CloseControlLook::Macos => (LIGHT_SIZE / 2.0) as u8,
            CloseControlLook::Xfce => XFCE_BUTTON_RADIUS,
            CloseControlLook::Windows => 0,
        }
    }

    /// Paints the controls of `window_rect`, the close control in
    /// `close_control_state`.
    pub(crate) fn paint(self, painter: &Painter, window_rect: Rect, close_control_state: CloseControlState) {
        let close_rect = self.close_rect(window_rect);
        match self {
            CloseControlLook::Macos => paint_traffic_lights(painter, close_rect, close_control_state),
            CloseControlLook::Xfce => paint_xfce_close_button(painter, close_rect, close_control_state),
            CloseControlLook::Windows => paint_windows_close_button(painter, close_rect, close_control_state),
        }
    }
}

/// The close light in `close_rect`, then minimise and zoom, greyed.
fn paint_traffic_lights(painter: &Painter, close_rect: Rect, close_control_state: CloseControlState) {
    let (close_fill, close_border, close_cross) = match close_control_state {
        CloseControlState::Rest => (CLOSE_LIGHT_FILL, CLOSE_LIGHT_BORDER, None),
        CloseControlState::Hovered => (CLOSE_LIGHT_FILL, CLOSE_LIGHT_BORDER, Some(CLOSE_LIGHT_CROSS)),
        CloseControlState::Pressed => {
            (PRESSED_CLOSE_LIGHT_FILL, PRESSED_CLOSE_LIGHT_BORDER, Some(PRESSED_CLOSE_LIGHT_CROSS))
        }
        CloseControlState::Inactive => (GREY_LIGHT_FILL, GREY_LIGHT_BORDER, None),
    };
    paint_light(painter, close_rect.center(), close_fill, close_border);
    if let Some(close_cross) = close_cross {
        paint_cross(painter, close_rect.center(), LIGHT_CROSS_REACH, Stroke::new(LIGHT_CROSS_WIDTH, close_cross));
    }
    for index in 1..=2 {
        let light_centre = close_rect.center() + vec2(index as f32 * (LIGHT_SIZE + LIGHT_GAP), 0.0);
        paint_light(painter, light_centre, GREY_LIGHT_FILL, GREY_LIGHT_BORDER);
    }
}

/// A light, its border inside its size, as macOS draws it.
fn paint_light(painter: &Painter, centre: Pos2, fill: Color32, border: Color32) {
    let stroke_radius = (LIGHT_SIZE - LIGHT_BORDER_WIDTH) / 2.0;
    painter.circle(centre, stroke_radius, fill, Stroke::new(LIGHT_BORDER_WIDTH, border));
}

/// The cross in `close_rect`, on a square that the pointer turns red.
fn paint_xfce_close_button(painter: &Painter, close_rect: Rect, close_control_state: CloseControlState) {
    let (fill, cross) = match close_control_state {
        CloseControlState::Rest => (None, XFCE_CROSS),
        CloseControlState::Hovered => (Some(HOVERED_XFCE_BUTTON_FILL), Color32::WHITE),
        CloseControlState::Pressed => (Some(PRESSED_XFCE_BUTTON_FILL), Color32::WHITE),
        CloseControlState::Inactive => (None, INACTIVE_XFCE_CROSS),
    };
    if let Some(fill) = fill {
        painter.rect_filled(close_rect, CornerRadius::same(XFCE_BUTTON_RADIUS), fill);
    }
    paint_cross(painter, close_rect.center(), XFCE_CROSS_REACH, Stroke::new(XFCE_CROSS_WIDTH, cross));
}

/// The thin cross in `close_rect`, on a rectangle that the pointer turns
/// red.
fn paint_windows_close_button(painter: &Painter, close_rect: Rect, close_control_state: CloseControlState) {
    let (fill, cross) = match close_control_state {
        CloseControlState::Rest => (None, WINDOWS_CROSS),
        CloseControlState::Hovered => (Some(HOVERED_WINDOWS_BUTTON_FILL), WINDOWS_CROSS),
        CloseControlState::Pressed => (Some(PRESSED_WINDOWS_BUTTON_FILL), PRESSED_WINDOWS_CROSS),
        CloseControlState::Inactive => (None, INACTIVE_WINDOWS_CROSS),
    };
    if let Some(fill) = fill {
        painter.rect_filled(close_rect, CornerRadius::ZERO, fill);
    }
    paint_cross(painter, close_rect.center(), WINDOWS_CROSS_REACH, Stroke::new(WINDOWS_CROSS_WIDTH, cross));
}

/// A diagonal cross around `centre`, its arms reaching `reach` along each
/// axis.
fn paint_cross(painter: &Painter, centre: Pos2, reach: f32, stroke: Stroke) {
    painter.line_segment([centre + vec2(-reach, -reach), centre + vec2(reach, reach)], stroke);
    painter.line_segment([centre + vec2(reach, -reach), centre + vec2(-reach, reach)], stroke);
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Rect, pos2, vec2};

    use super::CloseControlLook;

    #[test]
    fn the_traffic_lights_sit_fourteen_points_from_the_top_left_corner() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_rect = CloseControlLook::Macos.close_rect(window_rect);

        // Verify
        assert_eq!(close_rect, Rect::from_min_max(pos2(14.0, 14.0), pos2(26.0, 26.0)));
    }

    #[test]
    fn the_xfce_close_button_sits_eight_points_from_the_top_right_corner() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_rect = CloseControlLook::Xfce.close_rect(window_rect);

        // Verify
        assert_eq!(close_rect, Rect::from_min_max(pos2(888.0, 8.0), pos2(912.0, 32.0)));
    }

    #[test]
    fn the_windows_close_button_is_flush_with_the_top_right_corner() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_rect = CloseControlLook::Windows.close_rect(window_rect);

        // Verify
        assert_eq!(close_rect, Rect::from_min_max(pos2(874.0, 0.0), pos2(920.0, 32.0)));
    }

    #[test]
    fn the_traffic_lights_hover_area_spans_all_three_lights() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let hover_rect = CloseControlLook::Macos.hover_rect(window_rect);

        // Verify
        assert_eq!(hover_rect, Rect::from_min_max(pos2(14.0, 14.0), pos2(66.0, 26.0)));
    }
}
