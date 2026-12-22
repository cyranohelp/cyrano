use cyrano_configuration::Shortcut;
use cyrano_configuration::ShortcutMode;
use cyrano_theme::{OUTLINE, RAISED, SECONDARY_TEXT, TEXT, Typeface, YELLOW};
use eframe::egui::{Align2, CornerRadius, Label, RichText, Sense, Stroke, StrokeKind, Ui, vec2};

use crate::settings_theme::BODY_SIZE;
use crate::setup::centred_contents::centred_contents;
use crate::setup::setup_app::SetupApp;
use crate::text::{SettingsText, SetupWizardText};
use crate::widgets::{needs_fn_on_a_laptop, shortcut_label};

const KEY_CAP_SIZE: f32 = 112.0;
const KEY_CAP_PADDING: f32 = 24.0;
const KEY_CAP_BORDER: f32 = 3.0;
/// The key cap's thicker bottom edge, which makes it look pressable.
const KEY_CAP_BOTTOM_BORDER: f32 = 8.0;
const KEY_CAP_FONT_SIZE: f32 = 34.0;

impl SetupApp {
    /// The first try: the shortcut as a large key cap, how to use it, and
    /// what to ask, which the desktop app, already running with the saved
    /// configuration, answers by pointing at "Fine".
    ///
    /// Known limit: under Wayland it names the configured shortcut, though
    /// the user may have chosen another trigger in GNOME's dialog, which the
    /// page of its dialogs shows.
    pub(crate) fn first_try_page(&mut self, ui: &mut Ui, text: &SettingsText, setup_wizard_text: &SetupWizardText) {
        let label = shortcut_label(&self.saved_form.shortcut, Shortcut::DEFAULT, &text.preferences.special_key_names);
        let template = match self.saved_form.configuration_file.shortcut_mode.unwrap_or_default() {
            ShortcutMode::PushToTalk => setup_wizard_text.push_to_talk_template,
            ShortcutMode::PressTwice => setup_wizard_text.press_twice_template,
        };
        let instruction = format!("{} {}", template.replace("{shortcut}", &label), setup_wizard_text.ask);
        centred_contents(ui, |ui| {
            key_cap(ui, &label);
            ui.add(Label::new(RichText::new(instruction).font(Typeface::regular(19.0)).color(SECONDARY_TEXT)).wrap());
            ui.add(
                Label::new(RichText::new(setup_wizard_text.first_request).font(Typeface::bold(22.0)).color(TEXT))
                    .wrap(),
            );
            if needs_fn_on_a_laptop(&self.saved_form.shortcut, Shortcut::DEFAULT) {
                let fn_hint = if cfg!(target_os = "windows") {
                    setup_wizard_text.laptop_fn_hint
                } else {
                    setup_wizard_text.fn_hint
                };
                ui.add(Label::new(RichText::new(fn_hint).font(Typeface::regular(BODY_SIZE)).color(OUTLINE)).wrap());
            }
        });
    }
}

/// The shortcut on a large raised key, square unless its label needs more.
fn key_cap(ui: &mut Ui, label: &str) {
    let font_id = Typeface::bold(KEY_CAP_FONT_SIZE);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font_id.clone(), TEXT);
    let width = (galley.size().x + 2.0 * KEY_CAP_PADDING).max(KEY_CAP_SIZE).min(ui.available_width());
    let (rect, _) = ui.allocate_exact_size(vec2(width, KEY_CAP_SIZE), Sense::hover());
    let painter = ui.painter();
    let corner_radius = CornerRadius::same(20);
    // The bottom edge is the border's colour showing below the raised face.
    painter.rect_filled(rect, corner_radius, YELLOW);
    let face = rect.shrink2(vec2(KEY_CAP_BORDER, 0.0));
    let face = face.with_min_y(rect.top() + KEY_CAP_BORDER).with_max_y(rect.bottom() - KEY_CAP_BOTTOM_BORDER);
    painter.rect(face, CornerRadius::same(17), RAISED, Stroke::NONE, StrokeKind::Inside);
    painter.text(face.center(), Align2::CENTER_CENTER, label, font_id, TEXT);
}
