use std::time::{Duration, Instant};

use cyrano_theme::{SECONDARY_TEXT, TEXT, Typeface};
use eframe::egui::{Label, RichText, Ui};

use cyrano_configuration::HelpersFile;

use crate::helpers::helpers_notice::HelpersNotice;
use crate::helpers::helpers_state::Draft;
use crate::helpers::photo_of_picture::{LARGEST_HELPER_PHOTO_SIDE, LARGEST_USER_PHOTO_SIDE};
use crate::helpers::pick_photo::pick_photo;
use crate::helpers::user_profile_state::UserProfileNotice;
use crate::pages::helper_row::{draft_row, helper_row};
use crate::pages::helpers_action::HelpersAction;
use crate::pages::user_profile_row::user_profile_row;
use crate::settings_app::SettingsApp;
use crate::settings_theme::BODY_SIZE;
use crate::text::{HelpersPageText, SettingsText};
use crate::widgets::{ButtonLook, LineIcon, StatusTone, settings_button_with_icon, status_line};

/// How often the page asks a running pairing where it has got to.
const PAIRING_POLL_INTERVAL: Duration = Duration::from_millis(100);
const INTRODUCTION_WIDTH: f32 = 560.0;

impl SettingsApp {
    /// The user's own row, then the helpers, each in a row as tall as the
    /// others, but for the one whose pairing code shows, which grows and
    /// shrinks back in a transition, the row being edited, and the button
    /// that adds one, which always stays.
    pub(crate) fn helpers_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        let page_text = text.helpers;
        let helpers_state = &mut self.helpers;
        helpers_state.update(Instant::now());
        if helpers_state.following() {
            ui.ctx().request_repaint_after(PAIRING_POLL_INTERVAL);
        }
        // Closer to the title than the page's rows are to each other.
        ui.add_space(-10.0);
        ui.scope(|ui| {
            ui.set_max_width(INTRODUCTION_WIDTH);
            let introduction = RichText::new(page_text.introduction).font(Typeface::regular(BODY_SIZE));
            ui.add(Label::new(introduction.color(SECONDARY_TEXT)).wrap());
        });
        section_label(ui, page_text.your_profile);
        let user_profile_action = user_profile_row(ui, &mut self.user_profile, page_text, text.text_field_menu);
        if let Some(notice) = self.user_profile.notice {
            status_line(ui, StatusTone::Failure, user_profile_notice_text(notice, page_text));
        }
        section_label(ui, page_text.your_helpers);
        let mut helpers_action = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                let mut helpers_action = None;
                let helpers = helpers_state.helpers.clone().unwrap_or_default();
                for helper in &helpers {
                    let row_state = helpers_state.row_state(helper);
                    let row_action = match &mut helpers_state.draft {
                        Some(draft) if draft.id == Some(helper.id) => {
                            draft_row(ui, draft, page_text, text.text_field_menu)
                        }
                        Some(_) | None => helper_row(ui, helper, &row_state, page_text),
                    };
                    helpers_action = helpers_action.or(row_action);
                }
                if let Some(draft @ Draft { id: None, .. }) = &mut helpers_state.draft {
                    helpers_action = helpers_action.or(draft_row(ui, draft, page_text, text.text_field_menu));
                }
                helpers_action
            })
            .inner;
        // Under the list: a secondary button with a plus.
        let add_button =
            settings_button_with_icon(ui, page_text.add_helper, ButtonLook::Secondary, true, LineIcon::Plus);
        if add_button.clicked() {
            helpers_action = Some(HelpersAction::StartAdding);
        }
        helpers_action = user_profile_action.or(helpers_action);
        if let Some(notice) = helpers_state.notice {
            let (status_tone, text) = notice_status_line(notice, page_text);
            status_line(ui, status_tone, text);
        }
        match helpers_action {
            Some(HelpersAction::StartAdding) => helpers_state.start_adding(),
            Some(HelpersAction::StartEditing { helper_id }) => helpers_state.start_editing(helper_id),
            Some(HelpersAction::CancelDraft) => helpers_state.cancel_draft(),
            Some(HelpersAction::PickPhoto) => {
                if let Some(photo) =
                    pick_photo(page_text.pictures, LARGEST_HELPER_PHOTO_SIDE, HelpersFile::MAXIMUM_PHOTO_LENGTH)
                {
                    helpers_state.set_draft_photo(photo);
                }
            }
            Some(HelpersAction::SaveDraft) => helpers_state.save_draft(),
            // Pairing gives the helper the user's name.
            Some(HelpersAction::AddWithPairingCode) => {
                if self.user_profile.name_saved() {
                    helpers_state.add_with_pairing_code();
                }
            }
            Some(HelpersAction::GeneratePairingCode { helper_id }) => {
                if self.user_profile.name_saved() {
                    helpers_state.generate_pairing_code(helper_id);
                }
            }
            Some(HelpersAction::ClosePairingCode) => helpers_state.close_pairing_code(),
            Some(HelpersAction::Remove { helper_id }) => helpers_state.remove(helper_id),
            Some(HelpersAction::PickUserPhoto) => {
                if let Some(photo) =
                    pick_photo(page_text.pictures, LARGEST_USER_PHOTO_SIDE, HelpersFile::MAXIMUM_USER_PHOTO_LENGTH)
                {
                    self.user_profile.set_photo(photo);
                }
            }
            Some(HelpersAction::SaveUserProfile) => self.user_profile.save(),
            None => {}
        }
    }
}

fn user_profile_notice_text(notice: UserProfileNotice, page_text: &HelpersPageText) -> &'static str {
    match notice {
        UserProfileNotice::NameNeeded => page_text.name_needed,
        UserProfileNotice::PhotoUnreadable => page_text.photo_unreadable,
        UserProfileNotice::SaveFailed => page_text.your_profile_save_failed,
    }
}

/// The label above a group of rows.
fn section_label(ui: &mut Ui, label: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(label).font(Typeface::bold(BODY_SIZE)).color(TEXT));
}

/// The tone and text of the status line that says `notice`.
fn notice_status_line(notice: HelpersNotice, page_text: &HelpersPageText) -> (StatusTone, &'static str) {
    match notice {
        HelpersNotice::PhotoUnreadable => (StatusTone::Failure, page_text.photo_unreadable),
        HelpersNotice::SaveFailed => (StatusTone::Failure, page_text.save_failed),
        HelpersNotice::PairingFailed => (StatusTone::Failure, page_text.pairing_failed),
        HelpersNotice::PairingExpired => (StatusTone::Attention, page_text.pairing_expired),
        HelpersNotice::WrongPairingCode => (StatusTone::Attention, page_text.wrong_pairing_code),
        HelpersNotice::RemoveFailed => (StatusTone::Failure, page_text.remove_failed),
    }
}
