use cyrano_configuration::{KeyedAiProvider, Language};
use cyrano_theme::TEXT;
use eframe::egui::{Align, Label, Layout, RichText, Ui, vec2};

use crate::AccountPlan;
use crate::account::account_state::{AccountKnowledge, AccountNotice, AccountOperation};
use crate::ai_provider_tiles::ai_provider_tiles;
use crate::provider_key::provider_key_editor::provider_key_editor;
use crate::provider_options::provider_options_section::provider_options_section;
use crate::settings_app::SettingsApp;
use crate::settings_theme::{BODY_SIZE, CONTROL_HEIGHT, SETTINGS_FIELD_LOOK, SETTINGS_FORM_LOOK};
use crate::text::SettingsText;
use crate::widgets::{
    ButtonLook, StatusTone, form_row, main_button, note, settings_button, small_field, status_line, usage_bar,
};

/// Wide enough for an invitation code.
const INVITATION_FIELD_WIDTH: f32 = 240.0;

impl SettingsApp {
    /// The choice of the AI provider, and then, for OpenAI or Gemini, its
    /// provider key and, under their heading, its provider options, or, for
    /// Cyrano, the account.
    pub(crate) fn ai_provider_page(&mut self, ui: &mut Ui, text: &SettingsText, language: Language) {
        form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.provider_label, |ui| {
            ai_provider_tiles(
                ui,
                &mut self.form.configuration_file.ai_provider,
                self.saved_form.configuration_file.ai_provider,
                text.ai_provider,
            );
        });
        match self.form.configuration_file.ai_provider.unwrap_or_default().keyed() {
            None => self.account_section(ui, text, language),
            Some(keyed_ai_provider) => {
                self.provider_key_section(ui, text, keyed_ai_provider);
                provider_options_section(
                    ui,
                    &mut self.form,
                    &self.saved_form,
                    &mut self.voice_sample,
                    keyed_ai_provider,
                    text,
                    language,
                );
            }
        }
    }

    /// The field of the provider key of `keyed_ai_provider`, checked.
    fn provider_key_section(&mut self, ui: &mut Ui, text: &SettingsText, keyed_ai_provider: KeyedAiProvider) {
        form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.provider_key_label, |ui| {
            provider_key_editor(
                ui,
                self.form.provider_key_field(keyed_ai_provider),
                &mut self.provider_key_checker,
                keyed_ai_provider,
                text.ai_provider,
                text.text_field_menu,
                &SETTINGS_FIELD_LOOK,
            );
        });
    }

    /// Signed out: the main button, which signs in. Signed in: the account,
    /// its plan, this month's usage, a field for an invitation code, and
    /// signing out.
    fn account_section(&mut self, ui: &mut Ui, text: &SettingsText, language: Language) {
        self.account.update();
        let context = ui.ctx().clone();
        let running_operation = self.account.running_operation();
        let idle = running_operation.is_none();
        match self.account.knowledge.clone() {
            AccountKnowledge::SignedOut => {
                note(ui, text.ai_provider.sign_in_hint);
                ui.add_space(6.0);
                // A sign-in left unfinished in the browser can be started
                // again: the new one replaces it.
                let can_sign_in = matches!(running_operation, None | Some(AccountOperation::SignIn));
                if main_button(ui, text.ai_provider.sign_in, ButtonLook::Primary, can_sign_in).clicked() {
                    self.account.sign_in(&context, language);
                }
                if running_operation == Some(AccountOperation::SignIn) {
                    waiting(ui, text.ai_provider.sign_in_waiting);
                }
            }
            AccountKnowledge::Checking { email } => {
                form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.email_label, |ui| value(ui, &email));
                waiting(ui, text.ai_provider.checking_account);
            }
            AccountKnowledge::Unreachable { email } => {
                form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.email_label, |ui| value(ui, &email));
                if settings_button(ui, text.ai_provider.try_again, ButtonLook::Secondary, idle).clicked() {
                    self.account.check_status(&context);
                }
            }
            AccountKnowledge::Outdated { email } => {
                form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.email_label, |ui| value(ui, &email));
            }
            AccountKnowledge::SignedIn(account_status) => {
                form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.email_label, |ui| value(ui, &account_status.email));
                let plan_name = match account_status.plan {
                    AccountPlan::None => text.ai_provider.plan_none,
                    AccountPlan::Beta => text.ai_provider.plan_beta,
                };
                form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.plan_label, |ui| value(ui, plan_name));
                match account_status.plan {
                    AccountPlan::None => {}
                    AccountPlan::Beta => form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.usage_label, |ui| {
                        let used_share = account_status.used_share();
                        ui.add_space(12.0);
                        usage_bar(ui, used_share);
                        let percent = (used_share * 100.0).round().to_string();
                        note(ui, text.ai_provider.usage_template.replace("{percent}", &percent));
                        if used_share >= 1.0 {
                            note(ui, text.ai_provider.allowance_used_up_hint);
                        }
                    }),
                }
                form_row(ui, &SETTINGS_FORM_LOOK, text.ai_provider.invitation_label, |ui| {
                    if account_status.plan == AccountPlan::None {
                        note(ui, text.ai_provider.no_plan_hint);
                    }
                    // An S field, as tall as the button beside it, the two
                    // centred on a control's line, as the label is.
                    let line_size = vec2(ui.available_width(), CONTROL_HEIGHT);
                    ui.allocate_ui_with_layout(line_size, Layout::left_to_right(Align::Center), |ui| {
                        ui.set_min_height(CONTROL_HEIGHT);
                        small_field(
                            ui,
                            &mut self.account.invitation_code,
                            |invitation_field| invitation_field.desired_width(INVITATION_FIELD_WIDTH),
                            text.text_field_menu,
                        );
                        let can_redeem = idle && !self.account.invitation_code.trim().is_empty();
                        if settings_button(ui, text.ai_provider.redeem, ButtonLook::Primary, can_redeem).clicked() {
                            self.account.redeem(&context);
                        }
                    });
                });
                ui.add_space(12.0);
                if settings_button(ui, text.ai_provider.sign_out, ButtonLook::Secondary, idle).clicked() {
                    self.account.sign_out(&context);
                }
            }
        }
        if let Some(account_notice) = self.account.notice {
            let notice_text = match account_notice {
                AccountNotice::SignInFailed => text.ai_provider.sign_in_failed,
                AccountNotice::UnknownInvitation => text.ai_provider.unknown_invitation,
                AccountNotice::Unreachable => text.ai_provider.unreachable,
                AccountNotice::DesktopAppOutdated => text.ai_provider.desktop_app_outdated,
            };
            status_line(ui, StatusTone::Failure, notice_text);
        }
    }
}

/// A value of the account, centred on a control's line so that it lines up
/// with its label.
fn value(ui: &mut Ui, text: &str) {
    let row_size = vec2(ui.available_width(), CONTROL_HEIGHT);
    ui.allocate_ui_with_layout(row_size, Layout::left_to_right(Align::Center), |ui| {
        ui.add(Label::new(RichText::new(text).size(BODY_SIZE).color(TEXT)).wrap());
    });
}

fn waiting(ui: &mut Ui, text: &str) {
    status_line(ui, StatusTone::Pending, text);
}
