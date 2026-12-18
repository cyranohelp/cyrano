use eframe::egui::Ui;

use crate::settings_theme::SETTINGS_FORM_LOOK;
use crate::widgets::{form_row, note, switch};

/// The row of the switch, labelled `switch_label`, that asks the AI provider
/// to answer faster at a higher price, `faster`, which is off unless set,
/// with `speed_note` under it.
pub(crate) fn speed_row(
    ui: &mut Ui,
    speed_label: &str,
    faster: &mut Option<bool>,
    saved_faster: Option<bool>,
    switch_label: &str,
    speed_note: &str,
) {
    form_row(ui, &SETTINGS_FORM_LOOK, speed_label, |ui| {
        let mut on = faster.unwrap_or(false);
        if switch(ui, &mut on, switch_label) {
            // Going back to the saved value restores what the file had.
            // Otherwise off, the default, is left out of the file.
            *faster = if on == saved_faster.unwrap_or(false) { saved_faster } else { on.then_some(true) };
        }
        note(ui, speed_note);
    });
}
