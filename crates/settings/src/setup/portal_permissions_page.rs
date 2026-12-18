use cyrano_configuration::Shortcut;
use cyrano_theme::{SECONDARY_TEXT, SURFACE, TEXT, Typeface, YELLOW};
use eframe::egui::{Align, CornerRadius, Label, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::pages::row_frame::{name_and_detail, row_frame};
use crate::permission::portal_permissions_state::PortalAnswers;
use crate::settings_theme::{BODY_SIZE, DETAIL_SIZE, NAME_SIZE, SMALL_HEIGHT};
use crate::setup::gnome_dialog_drawings::{add_keyboard_shortcuts_drawing, share_screen_drawing};
use crate::setup::setup_app::SetupApp;
use crate::setup::trigger_keys::trigger_keys;
use crate::text::{SettingsText, SetupWizardText};
use crate::widgets::{
    ButtonLook, LineIcon, StatusDisc, StatusTone, settings_button, settings_button_with_icon, shortcut_label,
    status_line,
};
use crate::{BoundTriggers, ScreenSharing};

const GAP: f32 = 16.0;
/// An instruction's line, which the canvas makes 1.35 times its text, and
/// the room of two of them, so that both drawings start level.
const INSTRUCTION_HEIGHT: f32 = 54.0;
const ROW_GAP: f32 = 12.0;
/// The attention message's padding, across and down, and its icon.
const MESSAGE_PADDING: [f32; 2] = [20.0, 16.0];
const MESSAGE_ICON_SIZE: f32 = 24.0;

impl SetupApp {
    /// Under Wayland, GNOME's two dialogs, which ask for the shortcut and
    /// the screen: before, what each will show and what to press in it,
    /// with the button that brings them up; after, what became of each,
    /// with "Riprova" on what was not granted, and once both are, that
    /// Cyrano sees the clicks only after a new login.
    pub(crate) fn portal_permissions_page(
        &mut self,
        ui: &mut Ui,
        text: &SettingsText,
        setup_wizard_text: &SetupWizardText,
    ) {
        let shortcut_keys = shortcut_label(&self.form.shortcut, Shortcut::DEFAULT, &text.preferences.special_key_names);
        let shortcut = (text.preferences.shortcut_label, shortcut_keys.as_str());
        let Some(portal_permissions_state) = &mut self.portal_permissions else {
            return;
        };
        let context = ui.ctx().clone();
        let asking = portal_permissions_state.asking();
        ui.spacing_mut().item_spacing.y = GAP;
        let asked = match &portal_permissions_state.answers {
            None => instructions(ui, setup_wizard_text, shortcut, asking),
            Some(answers) => outcome(ui, setup_wizard_text, answers, asking),
        };
        if asked {
            portal_permissions_state.ask(&context);
        }
    }
}

/// What the two dialogs will show and what to press in each, and the button
/// that brings them up, or, while they show, a line that says to answer
/// them. The first dialog lists `shortcut`, what it does and its keys.
/// Returns whether the user pressed it.
fn instructions(ui: &mut Ui, setup_wizard_text: &SetupWizardText, shortcut: (&str, &str), asking: bool) -> bool {
    let two_dialogs = RichText::new(setup_wizard_text.two_dialogs).font(Typeface::regular(BODY_SIZE));
    ui.add(Label::new(two_dialogs.color(SECONDARY_TEXT)).wrap());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let column_width = (ui.available_width() - GAP) / 2.0;
        ui.allocate_ui(vec2(column_width, 0.0), |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                instruction(ui, 1, setup_wizard_text.press_add);
                add_keyboard_shortcuts_drawing(ui, setup_wizard_text, shortcut);
            });
        });
        ui.allocate_ui(vec2(column_width, 0.0), |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                instruction(ui, 2, setup_wizard_text.choose_screen_then_share);
                share_screen_drawing(ui, setup_wizard_text);
            });
        });
    });
    let mut show_dialogs = false;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), SMALL_HEIGHT), Layout::left_to_right(Align::Center), |ui| {
        // As tall as the button, so that the line that replaces it while
        // the dialogs show takes the same room.
        ui.set_min_height(SMALL_HEIGHT);
        if asking {
            status_line(ui, StatusTone::Pending, setup_wizard_text.answer_dialogs);
        } else {
            let button = settings_button(ui, setup_wizard_text.show_dialogs, ButtonLook::Primary, true);
            show_dialogs = button.clicked();
        }
    });
    show_dialogs
}

/// A row for the shortcut and one for the screen, each with "Riprova" when
/// it was not granted, and under them what to press again in the dialogs, or
/// once both are granted, that a new login is needed. Returns whether the
/// user asked to bring the dialogs up again, where only what was not granted
/// asks.
fn outcome(ui: &mut Ui, setup_wizard_text: &SetupWizardText, answers: &PortalAnswers, asking: bool) -> bool {
    ui.spacing_mut().item_spacing.y = ROW_GAP;
    let shortcut_detail = answers
        .bound_triggers
        .as_ref()
        .map(|bound_triggers| bound_trigger_detail(bound_triggers, setup_wizard_text).unwrap_or_default());
    let shortcut_retry = permission_row(
        ui,
        setup_wizard_text.shortcut_name,
        shortcut_detail.as_deref().unwrap_or(setup_wizard_text.shortcut_not_added),
        shortcut_detail.is_some(),
        (setup_wizard_text.retry, !asking),
    );
    let screen_detail = match answers.screen_sharing {
        ScreenSharing::Shared => setup_wizard_text.screen_shared,
        ScreenSharing::NotShared => setup_wizard_text.screen_not_shared,
        ScreenSharing::OtherScreenShared => setup_wizard_text.other_screen_shared,
    };
    let screen_shared = answers.screen_sharing == ScreenSharing::Shared;
    let screen_retry = permission_row(
        ui,
        setup_wizard_text.screen_name,
        screen_detail,
        screen_shared,
        (setup_wizard_text.retry, !asking),
    );
    if asking {
        status_line(ui, StatusTone::Pending, setup_wizard_text.answer_dialogs);
    } else {
        if answers.bound_triggers.is_none() {
            status_line(ui, StatusTone::Info, setup_wizard_text.add_in_dialog);
        }
        if !screen_shared {
            status_line(ui, StatusTone::Info, setup_wizard_text.share_in_dialog);
        }
    }
    if answers.granted() {
        ui.add_space(ROW_GAP);
        log_in_again_message(ui, setup_wizard_text);
    }
    shortcut_retry || screen_retry
}

/// The keys of the trigger that GNOME bound, then what it does: none if GNOME
/// described none.
fn bound_trigger_detail(bound_triggers: &BoundTriggers, setup_wizard_text: &SetupWizardText) -> Option<String> {
    let trigger = bound_triggers.shortcut.as_ref()?;
    Some(setup_wizard_text.shortcut_keys_template.replace("{keys}", &trigger_keys(trigger)))
}

/// A permission's row: its status disc, its name and `detail`, and, when not
/// `granted`, the retry button, `(label, enabled)`. Returns whether it was
/// pressed.
fn permission_row(ui: &mut Ui, name: &str, detail: &str, granted: bool, (retry, enabled): (&str, bool)) -> bool {
    row_frame(ui, |ui| {
        let status_disc = if granted { StatusDisc::Success } else { StatusDisc::Failure };
        status_disc.show(ui);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let retried = !granted
                && settings_button_with_icon(ui, retry, ButtonLook::Primary, enabled, LineIcon::Restart).clicked();
            let detail_height = ui.fonts_mut(|fonts| fonts.row_height(&Typeface::regular(DETAIL_SIZE)));
            name_and_detail(ui, name, detail_height, |ui| {
                let detail = RichText::new(detail).font(Typeface::regular(DETAIL_SIZE)).color(SECONDARY_TEXT);
                ui.add(Label::new(detail).truncate());
            });
            retried
        })
        .inner
    })
}

/// The yellow-ringed message that Cyrano sees the clicks only once GNOME
/// Shell has loaded its extension, at the next login after its installation.
fn log_in_again_message(ui: &mut Ui, setup_wizard_text: &SetupWizardText) {
    let [horizontal_padding, vertical_padding] = MESSAGE_PADDING;
    let width = ui.available_width();
    let text_width = width - 2.0 * horizontal_padding - MESSAGE_ICON_SIZE - 12.0;
    let title_galley = ui.painter().layout(
        setup_wizard_text.log_in_again_title.to_string(),
        Typeface::bold(NAME_SIZE),
        TEXT,
        text_width,
    );
    let body_galley =
        ui.painter().layout(setup_wizard_text.log_in_again.to_string(), Typeface::regular(BODY_SIZE), TEXT, text_width);
    let height = 2.0 * vertical_padding + title_galley.size().y + 4.0 + body_galley.size().y;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(16), SURFACE, Stroke::new(2.0, YELLOW), StrokeKind::Inside);
    let icon_rect = Rect::from_min_size(
        rect.min + vec2(horizontal_padding, vertical_padding + 1.0),
        vec2(MESSAGE_ICON_SIZE, MESSAGE_ICON_SIZE),
    );
    LineIcon::AttentionRing.paint(painter, icon_rect, YELLOW, 2.2);
    let text_left = icon_rect.right() + 12.0;
    let title_height = title_galley.size().y;
    painter.galley(pos2(text_left, rect.top() + vertical_padding), title_galley, TEXT);
    painter.galley(pos2(text_left, rect.top() + vertical_padding + title_height + 4.0), body_galley, TEXT);
}

/// An instruction: its number on a yellow disc, beside its text, as tall as
/// two lines of it.
fn instruction(ui: &mut Ui, number: u8, text: &str) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), INSTRUCTION_HEIGHT),
        Layout::left_to_right(Align::Min),
        |ui| {
            ui.set_min_height(INSTRUCTION_HEIGHT);
            ui.spacing_mut().item_spacing.x = 12.0;
            StatusDisc::Number(number).show(ui);
            ui.add(Label::new(RichText::new(text).font(Typeface::regular(NAME_SIZE)).color(TEXT)).wrap());
        },
    );
}
