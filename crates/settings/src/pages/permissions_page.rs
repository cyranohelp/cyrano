use cyrano_theme::{SECONDARY_TEXT, TEXT, Typeface};
use eframe::egui::{Align, Label, Layout, RichText, Ui};

use crate::MicrophonePermission;
use crate::pages::row_frame::{name_and_detail, row_frame};
use crate::permission::permissions_state::{MicrophoneTestState, PermissionsState};
use crate::permission::place_instruction::place_instruction;
use crate::settings_app::SettingsApp;
use crate::settings_theme::{BODY_SIZE, DETAIL_SIZE};
use crate::text::{PermissionsPageText, SettingsText};
use crate::widgets::{ButtonLook, StatusDisc, level_bars, numbered_instruction, settings_button};

/// The instructions start under the permission's name, past its row's
/// padding and its disc.
const INSTRUCTIONS_INDENT: f32 = 52.0;

impl SettingsApp {
    /// The microphone and, where the system asks for it, screen recording,
    /// each in a row with the status disc of its state: the granted microphone shows its levels, and a
    /// missing permission comes with what grants it.
    pub(crate) fn permissions_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        let Some(permissions_state) = &mut self.permissions else {
            return;
        };
        let permissions_text = text.permissions;
        permissions_state.request_screen_recording();
        ui.spacing_mut().item_spacing.y = 10.0;
        microphone_row(ui, permissions_state, permissions_text);
        if let Some(screen_recording) = permissions_state.screen_recording
            && screen_recording_section(ui, permissions_state, screen_recording, permissions_text)
        {
            self.restart(ui.ctx());
        }
    }
}

fn microphone_row(ui: &mut Ui, permissions_state: &mut PermissionsState, permissions_text: &PermissionsPageText) {
    let context = ui.ctx().clone();
    let requesting = permissions_state.requesting_microphone();
    let microphone_permission = permissions_state.permissions.microphone();
    if microphone_permission == MicrophonePermission::Granted {
        permissions_state.start_microphone_test(&context);
    }
    let levels = permissions_state.microphone_test_levels(&context);
    let test_failed = matches!(permissions_state.microphone_test, Some(MicrophoneTestState::Failed));
    let (status_disc, status) = match microphone_permission {
        MicrophonePermission::Granted if test_failed => (StatusDisc::Failure, permissions_text.microphone_test_failed),
        MicrophonePermission::Granted => (StatusDisc::Success, permissions_text.microphone_granted),
        MicrophonePermission::Denied => (StatusDisc::Failure, permissions_text.microphone_denied),
        MicrophonePermission::NotAsked => (StatusDisc::Attention, permissions_text.microphone_not_asked),
    };
    row_frame(ui, |ui| {
        status_disc.show(ui);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            match microphone_permission {
                MicrophonePermission::Granted => {
                    if let Some(levels) = &levels {
                        level_bars(ui, levels);
                    }
                }
                MicrophonePermission::Denied => {
                    let open_microphone_settings = permissions_text.open_microphone_settings();
                    if settings_button(ui, open_microphone_settings, ButtonLook::Secondary, true).clicked() {
                        permissions_state.permissions.open_microphone_settings();
                    }
                }
                MicrophonePermission::NotAsked => {
                    let allow_microphone = permissions_text.allow_microphone;
                    if settings_button(ui, allow_microphone, ButtonLook::Primary, !requesting).clicked() {
                        permissions_state.request_microphone(&context);
                    }
                }
            }
            permission_name_and_status(ui, permissions_text.microphone, status);
        });
    });
    if microphone_permission == MicrophonePermission::Denied
        && let Some(microphone_place) = permissions_text.microphone_place()
    {
        ui.horizontal(|ui| {
            ui.add_space(INSTRUCTIONS_INDENT);
            ui.add(
                Label::new(place_instruction(permissions_text.switch_on_microphone_in, microphone_place, Align::LEFT))
                    .wrap(),
            );
        });
    }
}

/// Screen recording, `screen_recording` saying whether it is granted.
/// Returns whether the user asked to restart.
fn screen_recording_section(
    ui: &mut Ui,
    permissions_state: &mut PermissionsState,
    screen_recording: bool,
    permissions_text: &PermissionsPageText,
) -> bool {
    let (status_disc, status) = if screen_recording {
        (StatusDisc::Success, permissions_text.screen_recording_granted)
    } else {
        (StatusDisc::Failure, permissions_text.screen_recording_denied)
    };
    row_frame(ui, |ui| {
        status_disc.show(ui);
        permission_name_and_status(ui, permissions_text.screen_recording, status);
    });
    if screen_recording {
        return false;
    }
    ui.add_space(6.0);
    let mut restart_requested = false;
    ui.horizontal(|ui| {
        ui.add_space(INSTRUCTIONS_INDENT);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 18.0;
            // The next thing to do is the primary button: opening the
            // system's settings, then, once they are open, restarting.
            let opened = permissions_state.system_settings_opened;
            numbered_instruction(ui, 1, |ui| {
                ui.add(
                    Label::new(place_instruction(
                        permissions_text.switch_on_in,
                        permissions_text.screen_recording_place,
                        Align::LEFT,
                    ))
                    .wrap(),
                );
                let button_look = if opened { ButtonLook::Secondary } else { ButtonLook::Primary };
                if settings_button(ui, permissions_text.open_system_settings, button_look, true).clicked() {
                    permissions_state.permissions.open_screen_recording_settings();
                    permissions_state.system_settings_opened = true;
                }
            });
            numbered_instruction(ui, 2, |ui| {
                ui.label(RichText::new(permissions_text.then_restart).font(Typeface::regular(BODY_SIZE)).color(TEXT));
                let button_look = if opened { ButtonLook::Primary } else { ButtonLook::Secondary };
                restart_requested = settings_button(ui, permissions_text.restart, button_look, true).clicked();
            });
        });
    });
    restart_requested
}

/// The permission's name and, under it, its state.
fn permission_name_and_status(ui: &mut Ui, name: &str, status: &str) {
    let detail_height = ui.fonts_mut(|fonts| fonts.row_height(&Typeface::regular(DETAIL_SIZE)));
    name_and_detail(ui, name, detail_height, |ui| {
        let detail = RichText::new(status).font(Typeface::regular(DETAIL_SIZE)).color(SECONDARY_TEXT);
        ui.add(Label::new(detail).truncate());
    });
}
