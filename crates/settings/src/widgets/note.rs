use cyrano_theme::OUTLINE;
use eframe::egui::{Label, RichText, Ui};

use crate::settings_theme::BODY_SIZE;

/// A sentence that explains a field, in the quieter grey.
pub(crate) fn note(ui: &mut Ui, text: impl Into<String>) {
    ui.add(Label::new(RichText::new(text).size(BODY_SIZE).color(OUTLINE)).wrap());
}
