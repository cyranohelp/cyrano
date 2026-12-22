use eframe::egui::{Align, Layout, Ui};

use crate::save_outcome::SaveOutcome;
use crate::settings_app::SettingsApp;
use crate::text::SettingsText;
use crate::widgets::{ButtonLook, StatusTone, main_button, status_line};

impl SettingsApp {
    /// At the right, the Save button, enabled when the form has changes, and
    /// before it what there is to save, or what the last save did. A
    /// configuration that could not be read counts as a change, since saving
    /// is what replaces it.
    pub(crate) fn save_bar(&mut self, ui: &mut Ui, text: &SettingsText) {
        let has_changes = self.form != self.saved_form || self.configuration_load_failed;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            if main_button(ui, text.save, ButtonLook::Primary, has_changes).clicked() {
                self.save();
            }
            let (tone, status) = match (&self.save_outcome, has_changes) {
                (Some(SaveOutcome::Saved), false) => (StatusTone::Success, text.saved.to_string()),
                // A failed save is of changes since undone.
                (
                    None
                    | Some(
                        SaveOutcome::InvalidShortcut
                        | SaveOutcome::NoAutostartEntry
                        | SaveOutcome::NoRunValue
                        | SaveOutcome::RequiresSystemApproval
                        | SaveOutcome::Failed(_),
                    ),
                    false,
                ) => (StatusTone::Info, text.no_changes.to_string()),
                (save_outcome, true) => {
                    match save_outcome.as_ref().and_then(|save_outcome| save_outcome.failure_message(text)) {
                        Some(failure_message) => (StatusTone::Failure, failure_message),
                        None => (StatusTone::Attention, text.changes_to_save.to_string()),
                    }
                }
            };
            status_line(ui, tone, &status);
        });
    }
}
