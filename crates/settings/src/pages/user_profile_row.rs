use eframe::egui::{Align, Key, Layout, Ui};

use crate::helpers::user_profile_state::UserProfileState;
use crate::pages::helper_row::{editable_portrait, small_name_field};
use crate::pages::helpers_action::HelpersAction;
use crate::pages::row_frame::row_frame;
use crate::text::{HelpersPageText, TextFieldMenuText};
use crate::widgets::{ButtonLook, settings_button};

/// The row of the user's own name and photo, which their helpers see: the
/// photo, which opens the file dialog, the name's field, and the button that
/// saves them once they change.
pub(crate) fn user_profile_row(
    ui: &mut Ui,
    user_profile_state: &mut UserProfileState,
    page_text: &HelpersPageText,
    text_field_menu_text: &TextFieldMenuText,
) -> Option<HelpersAction> {
    row_frame(ui, |ui| {
        let photo_clicked =
            editable_portrait(ui, &user_profile_state.name, user_profile_state.photo.as_deref(), page_text);
        let mut action = photo_clicked.then_some(HelpersAction::PickUserPhoto);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let changed = user_profile_state.changed();
            if settings_button(ui, page_text.save, ButtonLook::Primary, changed).clicked() {
                action = Some(HelpersAction::SaveUserProfile);
            }
            let name_field =
                small_name_field(ui, &mut user_profile_state.name, page_text.your_name_hint, text_field_menu_text);
            if name_field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) && changed {
                action = Some(HelpersAction::SaveUserProfile);
            }
        });
        action
    })
}
