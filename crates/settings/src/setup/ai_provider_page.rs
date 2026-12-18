use eframe::egui::Ui;

use crate::ai_provider_tiles::ai_provider_tiles;
use crate::provider_key::provider_key_editor::provider_key_editor;
use crate::setup::setup_app::SetupApp;
use crate::text::SettingsText;
use crate::widgets::FieldLook;

/// Larger than the settings window's, as the field is the page's one
/// control besides the tiles.
const PROVIDER_KEY_FIELD_LOOK: FieldLook = FieldLook { height: 56.0, font_size: 18.0, horizontal_margin: 18 };

impl SetupApp {
    /// The choice of OpenAI or Gemini, and the field of its provider key,
    /// checked as soon as it is pasted.
    pub(crate) fn ai_provider_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        ui.spacing_mut().item_spacing.y = 16.0;
        ai_provider_tiles(
            ui,
            &mut self.form.configuration_file.ai_provider,
            self.saved_form.configuration_file.ai_provider,
            text.ai_provider,
        );
        // The wizard offers only the AI providers reached with a key.
        let Some(keyed_ai_provider) = self.form.configuration_file.ai_provider.unwrap_or_default().keyed() else {
            return;
        };
        provider_key_editor(
            ui,
            self.form.provider_key_field(keyed_ai_provider),
            &mut self.provider_key_checker,
            keyed_ai_provider,
            text.ai_provider,
            text.text_field_menu,
            &PROVIDER_KEY_FIELD_LOOK,
        );
    }
}
