use cyrano_theme::{RAISED, SURFACE};
use eframe::egui::{Role, Sense, Ui, WidgetInfo, vec2};

use crate::settings_theme::CONTROL_HEIGHT;
use crate::widgets::form_look::FormLook;
use crate::widgets::shortcut_fields::shortcut_field::paint_key_field;

/// The trigger that the desktop bound a shortcut to, under Wayland, as the
/// shortcut field shows a shortcut, but with nothing to click: the desktop
/// keeps it, and only its own settings change it. It shows GNOME's own
/// description of the trigger.
pub(crate) fn bound_trigger_field(ui: &mut Ui, trigger_description: &str, form_look: &FormLook) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), CONTROL_HEIGHT), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, trigger_description));
    paint_key_field(ui, rect, (SURFACE, RAISED), trigger_description, None, form_look);
}
