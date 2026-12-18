use cyrano_configuration::KeyedAiProvider;
use cyrano_theme::{GREEN, RAISED, RED, YELLOW};
use eframe::egui::{Align, Hyperlink, Layout, RichText, Stroke, Ui};

use crate::ProviderKeyVerdict;
use crate::provider_key::provider_key_checker::{ProviderKeyChecker, ProviderKeyStatus};
use crate::provider_key::provider_key_field::ProviderKeyField;
use crate::settings_theme::{BODY_SIZE, OUTLINE_WIDTH};
use crate::text::{AiProviderPageText, TextFieldMenuText};
use crate::widgets::{FieldLook, StatusTone, note, single_line_edit, status_line, text_field_with_menu};

const STATUS_ROW_HEIGHT: f32 = 22.0;

/// The field of the provider key of `keyed_ai_provider`, outlined by whether
/// the provider accepts it, and below it what the check found and the link to
/// where the provider makes keys: the settings window's and the setup
/// wizard's. A keychain that could not be read leaves the key out.
pub(crate) fn provider_key_editor(
    ui: &mut Ui,
    provider_key_field: &mut ProviderKeyField,
    provider_key_checker: &mut ProviderKeyChecker,
    keyed_ai_provider: KeyedAiProvider,
    ai_provider_text: &AiProviderPageText,
    text_field_menu_text: &TextFieldMenuText,
    field_look: &FieldLook,
) {
    // How the provider's keys start, so that the user recognizes which key
    // goes here, and where the provider makes them.
    let (provider_key_hint, key_page_url) = match keyed_ai_provider {
        KeyedAiProvider::OpenAi => ("sk-…", "https://platform.openai.com/api-keys"),
        KeyedAiProvider::Gemini => ("AIza…", "https://aistudio.google.com/apikey"),
    };
    let Some(provider_key) = &mut provider_key_field.provider_key else {
        note(ui, ai_provider_text.provider_key_load_problem);
        return;
    };
    let provider_key_status = provider_key_checker.status(ui.ctx(), keyed_ai_provider, provider_key);
    let outline = match provider_key_status {
        ProviderKeyStatus::Checked(ProviderKeyVerdict::Accepted) => GREEN,
        ProviderKeyStatus::Checked(ProviderKeyVerdict::Refused) => RED,
        ProviderKeyStatus::Blank
        | ProviderKeyStatus::Checking
        | ProviderKeyStatus::Checked(ProviderKeyVerdict::Unknown) => RAISED,
    };
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.inactive.bg_stroke = Stroke::new(OUTLINE_WIDTH, outline);
        if outline != RAISED {
            widgets.hovered.bg_stroke = Stroke::new(OUTLINE_WIDTH, outline);
        }
        let provider_key_edit = single_line_edit(ui, provider_key, field_look).hint_text(provider_key_hint);
        text_field_with_menu(ui, provider_key_edit, true, text_field_menu_text);
    });
    // As tall as the status's text, not as a control: a row takes its height
    // from the interaction size of the ui it starts in.
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = STATUS_ROW_HEIGHT;
        ui.horizontal(|ui| {
            match provider_key_status {
                ProviderKeyStatus::Blank => {}
                ProviderKeyStatus::Checking => {
                    status_line(ui, StatusTone::Pending, ai_provider_text.provider_key_checking);
                }
                ProviderKeyStatus::Checked(ProviderKeyVerdict::Accepted) => {
                    status_line(ui, StatusTone::Success, ai_provider_text.provider_key_accepted);
                }
                ProviderKeyStatus::Checked(ProviderKeyVerdict::Refused) => {
                    status_line(ui, StatusTone::Failure, ai_provider_text.provider_key_refused);
                }
                ProviderKeyStatus::Checked(ProviderKeyVerdict::Unknown) => {
                    status_line(ui, StatusTone::Info, ai_provider_text.provider_key_unknown);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Hyperlink::from_label_and_url(
                    RichText::new(ai_provider_text.provider_key_help).size(BODY_SIZE).color(YELLOW).underline(),
                    key_page_url,
                ));
            });
        });
    });
}
