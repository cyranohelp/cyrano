use cyrano_theme::{OUTLINE, RAISED, RED, TEXT};
use eframe::egui::{
    Color32, CornerRadius, CursorIcon, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};

use crate::settings_theme::{OUTLINE_WIDTH, SMALL_HEIGHT, SMALL_RADIUS};
use crate::widgets::focus_ring::focus_ring;
use crate::widgets::line_icon::LineIcon;

/// The design system's S icon button's icon.
const ICON_SIZE: f32 = 20.0;

/// What an icon button does, which its outline and icon say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IconButtonLook {
    /// A white icon in the outline grey, such as editing.
    Neutral,
    /// A red icon in red, such as removing.
    Danger,
}

/// A square button that shows only `icon`, with a 2 point outline, as
/// `icon_button_look` says, such as a row's edit and remove buttons. `label`
/// names it, and shows when the pointer rests on it.
pub(crate) fn icon_button(ui: &mut Ui, icon: LineIcon, icon_button_look: IconButtonLook, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SMALL_HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let response = response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(label);
    let (outline, icon_colour) = match icon_button_look {
        IconButtonLook::Neutral => (OUTLINE, TEXT),
        IconButtonLook::Danger => (RED, RED),
    };
    let fill = if response.hovered() { RAISED } else { Color32::TRANSPARENT };
    if response.has_focus() {
        focus_ring(ui.painter(), rect, SMALL_RADIUS);
    }
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(SMALL_RADIUS), fill, Stroke::new(OUTLINE_WIDTH, outline), StrokeKind::Inside);
    icon.paint(painter, Rect::from_center_size(rect.center(), Vec2::splat(ICON_SIZE)), icon_colour, 2.2);
    response
}
