use cyrano_configuration::GuidanceInstructions;
use eframe::egui::{Margin, TextEdit, TextStyle, Ui};

use crate::settings_app::SettingsApp;
use crate::settings_theme::SETTINGS_FORM_LOOK;
use crate::text::SettingsText;
use crate::widgets::{ButtonLook, form_row, note, settings_button, text_field_with_menu};

/// The guidance instructions field's lines: enough to read a paragraph of
/// them.
const INSTRUCTIONS_ROWS: usize = 9;
/// The additional instructions field's lines: enough for a few of them.
const ADDITIONAL_INSTRUCTIONS_ROWS: usize = 6;
const INSTRUCTIONS_MARGIN: Margin = Margin::symmetric(14, 12);

impl SettingsApp {
    /// The guidance instructions with a button that restores the original,
    /// and the additional instructions.
    /// Each file's field is left out when it could not be read.
    pub(crate) fn advanced_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        let advanced_text = text.advanced;
        if let Some(guidance_instructions) = &mut self.form.guidance_instructions {
            form_row(ui, &SETTINGS_FORM_LOOK, advanced_text.guidance_instructions_label, |ui| {
                let guidance_instructions_edit = TextEdit::multiline(guidance_instructions)
                    .font(TextStyle::Monospace)
                    .margin(INSTRUCTIONS_MARGIN)
                    .desired_rows(INSTRUCTIONS_ROWS)
                    .desired_width(f32::INFINITY);
                text_field_with_menu(ui, guidance_instructions_edit, false, text.text_field_menu);
                note(ui, advanced_text.guidance_instructions_note);
                let restorable = guidance_instructions != GuidanceInstructions::DEFAULT;
                if settings_button(ui, advanced_text.restore_default, ButtonLook::Secondary, restorable).clicked() {
                    *guidance_instructions = GuidanceInstructions::DEFAULT.to_string();
                }
            });
        }
        if let Some(additional_instructions) = &mut self.form.additional_instructions {
            form_row(ui, &SETTINGS_FORM_LOOK, advanced_text.additional_instructions_label, |ui| {
                let additional_instructions_edit = TextEdit::multiline(additional_instructions)
                    .font(TextStyle::Body)
                    .margin(INSTRUCTIONS_MARGIN)
                    .desired_rows(ADDITIONAL_INSTRUCTIONS_ROWS)
                    .desired_width(f32::INFINITY);
                text_field_with_menu(ui, additional_instructions_edit, false, text.text_field_menu);
                note(ui, advanced_text.additional_instructions_note);
            });
        }
    }
}
