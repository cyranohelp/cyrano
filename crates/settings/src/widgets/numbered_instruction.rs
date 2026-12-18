use eframe::egui::Ui;

use crate::widgets::notice::StatusDisc;

/// Between an instruction's number and its text.
const NUMBER_GAP: f32 = 12.0;

/// A numbered instruction: its number on a yellow status disc, and beside
/// it what `add_contents` draws.
pub(crate) fn numbered_instruction(ui: &mut Ui, number: u8, add_contents: impl FnOnce(&mut Ui)) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = NUMBER_GAP;
        StatusDisc::Number(number).show(ui);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.add_space(2.0);
            add_contents(ui);
        });
    });
}
