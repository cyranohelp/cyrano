use cyrano_theme::{INK, OUTLINE, RAISED, RED, TEXT, Typeface, YELLOW, YELLOW_HOVER};
use eframe::egui::{
    Color32, CornerRadius, CursorIcon, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use crate::settings_theme::{BODY_SIZE, OUTLINE_WIDTH, SMALL_HEIGHT, SMALL_RADIUS};
use crate::widgets::focus_ring::focus_ring;
use crate::widgets::line_icon::LineIcon;

/// A button in the design system's looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonLook {
    /// Solid yellow with ink text: the one thing to do next.
    Primary,
    /// Outlined in the outline grey, with white text.
    Secondary,
    /// Outlined in red, with red text: what cannot be undone, such as
    /// forgetting everything.
    Danger,
}

/// The design system's S button: between the outline and the contents, at
/// the left and at the right, and its icon.
const PADDING: f32 = 16.0;
const ICON_SIZE: f32 = 18.0;
/// The gap between an icon and the label.
const ICON_GAP: f32 = 8.0;
/// On the icon's grid of 24, as the design system draws a button's icon.
const ICON_LINE_WIDTH: f32 = 2.6;
/// The setup wizard's "Indietro" and "Avanti", and "Salva", keep a width
/// of their own, so that a short label still makes a button easy to hit:
/// wide enough for every label of the wizard's footer in every language,
/// so that its buttons are as wide as each other.
const MAIN_MIN_WIDTH: f32 = 112.0;

/// An S button, the settings window's and the setup wizard's one size.
pub(crate) fn settings_button(ui: &mut Ui, label: &str, look: ButtonLook, enabled: bool) -> Response {
    button(ui, label, look, enabled, 0.0, None)
}

/// An S button with `icon` before its label.
pub(crate) fn settings_button_with_icon(
    ui: &mut Ui,
    label: &str,
    look: ButtonLook,
    enabled: bool,
    icon: LineIcon,
) -> Response {
    button(ui, label, look, enabled, 0.0, Some(icon))
}

/// The button that a page or the window is for, such as "Salva", or the
/// setup wizard's "Indietro" beside it: an S button at least as wide as
/// the others.
pub(crate) fn main_button(ui: &mut Ui, label: &str, look: ButtonLook, enabled: bool) -> Response {
    button(ui, label, look, enabled, MAIN_MIN_WIDTH, None)
}

/// An S button at least `min_width` wide, with `icon` before its label.
/// Under the pointer the primary turns the yellow hover, the secondary
/// takes the raised fill; disabled, either is raised with an outline-grey
/// label.
fn button(
    ui: &mut Ui,
    label: &str,
    look: ButtonLook,
    enabled: bool,
    min_width: f32,
    icon: Option<LineIcon>,
) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), Typeface::bold(BODY_SIZE), TEXT);
    let icon_width = if icon.is_some() { ICON_SIZE + ICON_GAP } else { 0.0 };
    let width = (galley.size().x + icon_width + 2.0 * PADDING).max(min_width);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, SMALL_HEIGHT), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    let hovered = enabled && response.hovered();
    let (fill, text_colour, stroke) = match (look, enabled) {
        (ButtonLook::Primary, true) => (if hovered { YELLOW_HOVER } else { YELLOW }, INK, Stroke::NONE),
        (ButtonLook::Secondary, true) => {
            (if hovered { RAISED } else { Color32::TRANSPARENT }, TEXT, Stroke::new(OUTLINE_WIDTH, OUTLINE))
        }
        (ButtonLook::Danger, true) => {
            (if hovered { RAISED } else { Color32::TRANSPARENT }, RED, Stroke::new(OUTLINE_WIDTH, RED))
        }
        (ButtonLook::Primary | ButtonLook::Secondary | ButtonLook::Danger, false) => (RAISED, OUTLINE, Stroke::NONE),
    };
    let corner_radius = CornerRadius::same(SMALL_RADIUS);
    if response.has_focus() {
        focus_ring(ui.painter(), rect, SMALL_RADIUS);
    }
    let painter = ui.painter();
    painter.rect(rect, corner_radius, fill, stroke, StrokeKind::Inside);
    let galley = painter.layout_no_wrap(label.to_string(), Typeface::bold(BODY_SIZE), text_colour);
    let contents_left = rect.center().x - (icon_width + galley.size().x) / 2.0;
    if let Some(icon) = icon {
        let icon_rect =
            Rect::from_min_size(pos2(contents_left, rect.center().y - ICON_SIZE / 2.0), vec2(ICON_SIZE, ICON_SIZE));
        icon.paint(painter, icon_rect, text_colour, ICON_LINE_WIDTH);
    }
    painter.galley(pos2(contents_left + icon_width, rect.center().y - galley.size().y / 2.0), galley, text_colour);
    response
}
