use cyrano_theme::{RED, TEXT, Typeface};
use eframe::egui::{Align, Label, RichText, Ui, vec2};

use crate::MicrophonePermission;
use crate::permission::permissions_state::MicrophoneTestState;
use crate::permission::place_instruction::place_instruction;
use crate::settings_theme::{BODY_SIZE, NAME_SIZE};
use crate::setup::centred_contents::centred_contents;
use crate::setup::pictured_permission::pictured_permission;
use crate::setup::setup_app::SetupApp;
use crate::setup::system_settings_drawing::system_settings_drawing;
use crate::text::{SettingsText, SetupWizardText};
use crate::widgets::{
    ButtonLook, LineIcon, level_bars, level_bars_width, numbered_instruction, settings_button,
    settings_button_with_icon,
};

const CONTROLS_HEIGHT: f32 = 96.0;
const INSTRUCTION_SIZE: f32 = NAME_SIZE;
/// Above and below an instruction's line, which the canvas makes 1.35 times
/// its text.
const INSTRUCTION_LEADING: f32 = 2.5;

impl SetupApp {
    /// The microphone: asking for it, then showing its levels, or, once
    /// refused, the system's settings, where it is granted again, and on
    /// Windows where in them.
    pub(crate) fn microphone_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        let Some(permissions_state) = &mut self.permissions else {
            return;
        };
        let permissions_text = text.permissions;
        let context = ui.ctx().clone();
        let requesting = permissions_state.requesting_microphone();
        let microphone_permission = permissions_state.permissions.microphone();
        if microphone_permission == MicrophonePermission::Granted {
            permissions_state.start_microphone_test(&context);
        }
        let levels = permissions_state.microphone_test_levels(&context);
        let test_failed = matches!(permissions_state.microphone_test, Some(MicrophoneTestState::Failed));
        centred_contents(ui, |ui| {
            pictured_permission(ui, LineIcon::Microphone, microphone_permission == MicrophonePermission::Granted);
            ui.allocate_ui(vec2(ui.available_width(), CONTROLS_HEIGHT), |ui| {
                // As tall in every state, so that the picture never moves.
                ui.set_min_height(CONTROLS_HEIGHT);
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    match microphone_permission {
                        MicrophonePermission::NotAsked => {
                            let allow = settings_button(
                                ui,
                                permissions_text.allow_microphone,
                                ButtonLook::Primary,
                                !requesting,
                            );
                            if allow.clicked() {
                                permissions_state.request_microphone(&context);
                            }
                        }
                        MicrophonePermission::Granted => {
                            if let Some(levels) = &levels {
                                ui.horizontal(|ui| {
                                    let bars_width = level_bars_width(levels.len());
                                    ui.add_space(((ui.available_width() - bars_width) / 2.0).max(0.0));
                                    level_bars(ui, levels);
                                });
                            }
                            if test_failed {
                                centred_failure(ui, permissions_text.microphone_test_failed);
                            }
                        }
                        MicrophonePermission::Denied => {
                            centred_failure(ui, permissions_text.microphone_denied);
                            if let Some(microphone_place) = permissions_text.microphone_place() {
                                let instruction = place_instruction(
                                    permissions_text.switch_on_microphone_in,
                                    microphone_place,
                                    Align::Center,
                                );
                                ui.add(Label::new(instruction).wrap());
                            }
                            let open = settings_button(
                                ui,
                                permissions_text.open_microphone_settings(),
                                ButtonLook::Primary,
                                true,
                            );
                            if open.clicked() {
                                permissions_state.permissions.open_microphone_settings();
                            }
                        }
                    }
                });
            });
        });
    }

    /// How to grant screen recording: switching Cyrano on in the system's
    /// settings, then restarting, as the system tells a process only once.
    pub(crate) fn screen_recording_page(
        &mut self,
        ui: &mut Ui,
        text: &SettingsText,
        setup_wizard_text: &SetupWizardText,
    ) {
        let permissions_text = text.permissions;
        let mut restart_requested = false;
        if let Some(permissions_state) = &mut self.permissions {
            permissions_state.request_screen_recording();
            ui.spacing_mut().item_spacing.y = 20.0;
            // The next thing to do is the primary button: opening the
            // system's settings, then, once they are open, restarting.
            let opened = permissions_state.system_settings_opened;
            numbered_instruction(ui, 1, |ui| {
                ui.spacing_mut().item_spacing.y = 12.0;
                instruction(ui, setup_wizard_text.switch_on_in_system_settings);
                system_settings_drawing(ui, permissions_text.screen_recording_place, &self.logo);
                let button_look = if opened { ButtonLook::Secondary } else { ButtonLook::Primary };
                let open = settings_button(ui, permissions_text.open_system_settings, button_look, true);
                if open.clicked() {
                    permissions_state.permissions.open_screen_recording_settings();
                    permissions_state.system_settings_opened = true;
                }
            });
            numbered_instruction(ui, 2, |ui| {
                ui.spacing_mut().item_spacing.y = 12.0;
                instruction(ui, permissions_text.then_restart);
                let button_look = if opened { ButtonLook::Primary } else { ButtonLook::Secondary };
                let restart =
                    settings_button_with_icon(ui, permissions_text.restart, button_look, true, LineIcon::Restart);
                restart_requested = restart.clicked();
            });
        }
        if restart_requested {
            self.restart(ui.ctx());
        }
    }

    /// Screen recording, granted: reached going back from the preferences
    /// once the restarted desktop app may record the screen.
    pub(crate) fn screen_recording_granted_page(&mut self, ui: &mut Ui) {
        centred_contents(ui, |ui| {
            pictured_permission(ui, LineIcon::Screen, true);
            ui.add_space(CONTROLS_HEIGHT);
        });
    }
}

/// An instruction's text, with the room of the canvas's taller lines above
/// and below it.
fn instruction(ui: &mut Ui, text: &str) {
    ui.add_space(INSTRUCTION_LEADING);
    ui.add(Label::new(RichText::new(text).font(Typeface::regular(INSTRUCTION_SIZE)).color(TEXT)).wrap());
    ui.add_space(INSTRUCTION_LEADING);
}

/// A failure in the middle of the page, in the status line's red bold text
/// without its cross ring: the status line reads from its own left, and
/// would not stay centred.
fn centred_failure(ui: &mut Ui, text: &str) {
    ui.add(Label::new(RichText::new(text).font(Typeface::bold(BODY_SIZE)).color(RED)).wrap());
}
