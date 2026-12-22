use cyrano_configuration::{ConfigurationFile, Language, LanguagePreference, Shortcut};
use eframe::egui::Ui;

use crate::BoundTriggers;
use crate::preferences::read_aloud_row::read_aloud_row;
use crate::preferences::shortcut_mode_row::shortcut_mode_row;
use crate::preferences::sound_effects_row::sound_effects_row;
use crate::preferences::update_installation_row::update_installation_row;
use crate::settings_form::SettingsForm;
use crate::text::{PreferencesPageText, language_name};
use crate::widgets::{
    FormLook, ShortcutFieldText, StatusTone, bound_trigger_field, choice_field, form_row, needs_fn_on_a_laptop, note,
    shortcut_field, status_line, switch,
};

/// The settings window's preferences: the language, the shortcut that asks
/// for help and its mode, reading aloud, the sound effects, start at login
/// when the form holds it, and on macOS how updates install, in the sizes of
/// `form_look`. Under a
/// shortcut that needs fn held on a MacBook, a note says so. Under the
/// `unregistered_shortcut`, which does not work, as the desktop app could not
/// register it or the desktop did not bind it, it says so. A shortcut that the desktop bound, in `bound_triggers`, shows its
/// trigger instead, which the form cannot change, and where GNOME's Settings
/// change it. The setup wizard draws its own, from the
/// rows that `shortcut_mode_row`, `read_aloud_row` and
/// `update_installation_row` share.
pub(crate) fn preference_fields(
    ui: &mut Ui,
    form: &mut SettingsForm,
    saved_form: &SettingsForm,
    unregistered_shortcut: Option<Shortcut>,
    bound_triggers: &BoundTriggers,
    preferences_text: &PreferencesPageText,
    form_look: &FormLook,
) {
    ui.spacing_mut().item_spacing.y = form_look.row_gap;
    form_row(ui, form_look, preferences_text.language_label, |ui| {
        choice_field(
            ui,
            "language",
            &mut form.configuration_file.language,
            saved_form.configuration_file.language,
            &LanguagePreference::ALL,
            |language_preference| language_preference_name(language_preference, preferences_text),
        );
    });
    let shortcut_field_text = ShortcutFieldText {
        click_to_change: preferences_text.shortcut_click_to_change,
        press_new_key: preferences_text.shortcut_press_new_key,
        special_key_names: &preferences_text.special_key_names,
    };
    form_row(ui, form_look, preferences_text.shortcut_label, |ui| {
        if let Some(bound_trigger) = &bound_triggers.shortcut {
            bound_trigger_field(ui, bound_trigger, form_look);
            status_line(ui, StatusTone::Info, preferences_text.bound_shortcut_note);
            return;
        }
        shortcut_field(ui, "shortcut", &mut form.shortcut, Shortcut::DEFAULT, &shortcut_field_text, form_look);
        if needs_fn_on_a_laptop(&form.shortcut, Shortcut::DEFAULT) {
            let fn_hint = if cfg!(target_os = "windows") {
                preferences_text.shortcut_laptop_fn_hint
            } else {
                preferences_text.shortcut_fn_hint
            };
            note(ui, fn_hint);
        }
        if is_unregistered(&form.shortcut, Shortcut::DEFAULT, unregistered_shortcut) {
            status_line(ui, StatusTone::Failure, preferences_text.shortcut_unregistered);
        }
    });
    shortcut_mode_row(ui, form, saved_form, preferences_text, form_look);
    read_aloud_row(ui, form, saved_form, preferences_text, form_look);
    sound_effects_row(ui, form, saved_form, preferences_text, form_look);
    if let Some(start_at_login_field) = &mut form.start_at_login {
        form_row(ui, form_look, preferences_text.start_at_login_label, |ui| {
            switch(ui, &mut start_at_login_field.enabled, preferences_text.start_at_login_switch);
        });
    }
    update_installation_row(ui, form, saved_form, preferences_text, form_look);
}

fn language_preference_name(language_preference: LanguagePreference, preferences_text: &PreferencesPageText) -> String {
    match language_preference {
        // The language the computer's locale chooses, which a file that
        // chooses none follows.
        LanguagePreference::Auto => preferences_text
            .language_auto_template
            .replace("{language}", language_name(ConfigurationFile::default().language())),
        LanguagePreference::Italian => language_name(Language::Italian).to_string(),
        LanguagePreference::English => language_name(Language::English).to_string(),
        LanguagePreference::Lithuanian => language_name(Language::Lithuanian).to_string(),
        LanguagePreference::Spanish => language_name(Language::Spanish).to_string(),
        LanguagePreference::French => language_name(Language::French).to_string(),
        LanguagePreference::German => language_name(Language::German).to_string(),
        LanguagePreference::Portuguese => language_name(Language::Portuguese).to_string(),
        LanguagePreference::Polish => language_name(Language::Polish).to_string(),
    }
}

/// Whether the shortcut typed as `typed_shortcut`, blank being
/// `default_shortcut`, is the `unregistered_shortcut`.
fn is_unregistered(typed_shortcut: &str, default_shortcut: Shortcut, unregistered_shortcut: Option<Shortcut>) -> bool {
    let shortcut = if typed_shortcut.trim().is_empty() { Ok(default_shortcut) } else { typed_shortcut.parse() };
    shortcut.is_ok_and(|shortcut| unregistered_shortcut == Some(shortcut))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_shortcut_whose_default_was_not_registered_is_unregistered() {
        // Exercise
        let unregistered = is_unregistered(" ", Shortcut::DEFAULT, Some(Shortcut::DEFAULT));

        // Verify
        assert!(unregistered);
    }

    #[test]
    fn a_typed_shortcut_other_than_the_unregistered_one_is_not_unregistered() {
        // Exercise
        let unregistered = is_unregistered("Ctrl+F10", Shortcut::DEFAULT, Some("F12".parse().unwrap()));

        // Verify
        assert!(!unregistered);
    }
}
