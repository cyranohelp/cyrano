//! The setup wizard's header and footer, around every page.

use cyrano_theme::{RAISED, TEXT, Typeface, YELLOW};
use eframe::egui::{
    Align, Color32, CornerRadius, Id, Label, Layout, Margin, Rect, RichText, Sense, Ui, Vec2, ViewportCommand, pos2,
    vec2,
};

use crate::settings_theme::NAME_SIZE;
use crate::setup::setup_app::SetupApp;
use crate::setup::setup_page::SetupPage;
use crate::sidebar_logo::SIDEBAR_LOGO_SIZE;
use crate::text::{SettingsText, SetupWizardText};
use crate::widgets::{ButtonLook, StatusTone, main_button, status_line};
use crate::window_chrome::close_control_look::CloseControlLook;
use crate::window_chrome::window_drag_area::window_drag_area;

const SEGMENT_SIZE: Vec2 = vec2(36.0, 6.0);
const SEGMENT_GAP: f32 = 6.0;
/// Between the close control and the header's contents beside it.
const HEADER_CLOSE_CONTROL_GAP: f32 = 16.0;
/// The header's margins: its contents start after the traffic lights, in
/// the top left corner, or the progress ends before the close button, in
/// the top right one. On the other side, the logo keeps its margin, and the
/// progress ends in line with the footer's buttons.
pub(crate) const HEADER_MARGIN: Margin = match CloseControlLook::OF_SYSTEM {
    CloseControlLook::Macos => Margin {
        left: (CloseControlLook::Macos.extent_from_edge() + HEADER_CLOSE_CONTROL_GAP) as i8,
        right: FOOTER_HORIZONTAL_MARGIN,
        top: 0,
        bottom: 0,
    },
    CloseControlLook::Xfce => Margin {
        left: 18,
        right: (CloseControlLook::Xfce.extent_from_edge() + HEADER_CLOSE_CONTROL_GAP) as i8,
        top: 0,
        bottom: 0,
    },
    CloseControlLook::Windows => Margin {
        left: 18,
        right: (CloseControlLook::Windows.extent_from_edge() + HEADER_CLOSE_CONTROL_GAP) as i8,
        top: 0,
        bottom: 0,
    },
};
/// Beside the footer's buttons.
pub(crate) const FOOTER_HORIZONTAL_MARGIN: i8 = 24;
pub(crate) const HEADER_HEIGHT: f32 = 72.0;
pub(crate) const FOOTER_HEIGHT: f32 = 84.0;
/// Around the page, between the header and the footer.
pub(crate) const PAGE_MARGIN: Margin = Margin { left: 64, right: 64, top: 28, bottom: 20 };

impl SetupApp {
    /// The logo, the wizard's name, as large as the settings window's beside
    /// its logo, and a segment for each part of the setup, yellow up to the
    /// current one. The close control is in the window's corner, outside it.
    /// Dragging it moves the window, which has no title bar.
    pub(crate) fn header(&mut self, ui: &mut Ui, setup_wizard_text: &SetupWizardText) {
        // The whole header, its margins included, as beside the traffic
        // lights.
        window_drag_area(ui, ui.clip_rect(), Id::unique("setup_header_drag"));
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(SIDEBAR_LOGO_SIZE), Sense::hover());
            let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(self.logo.id(), logo_rect, whole_texture, Color32::WHITE);
            ui.add(
                Label::new(RichText::new(setup_wizard_text.title).font(Typeface::bold(NAME_SIZE)).color(TEXT))
                    .selectable(false),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let permission_pages = self.permission_pages();
                let progress_count = SetupPage::progress_count(permission_pages);
                let progress = self.page.progress(permission_pages);
                let width = progress_count as f32 * SEGMENT_SIZE.x + (progress_count - 1) as f32 * SEGMENT_GAP;
                let (rect, _) = ui.allocate_exact_size(vec2(width, SEGMENT_SIZE.y), Sense::hover());
                for index in 0..progress_count {
                    let left = rect.left() + index as f32 * (SEGMENT_SIZE.x + SEGMENT_GAP);
                    let segment = Rect::from_min_size(pos2(left, rect.top()), SEGMENT_SIZE);
                    let colour = if index < progress { YELLOW } else { RAISED };
                    ui.painter().rect_filled(segment, CornerRadius::same(3), colour);
                }
            });
        });
    }

    /// "Indietro", unless on the first page, a failed save, and "Avanti",
    /// or "Fine" on the last page. `can_go_on` says whether "Avanti" is on.
    pub(crate) fn footer(
        &mut self,
        ui: &mut Ui,
        text: &SettingsText,
        setup_wizard_text: &SetupWizardText,
        can_go_on: bool,
    ) {
        let permission_pages = self.permission_pages();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            if let Some(previous_page) = self.page.back(permission_pages)
                && main_button(ui, setup_wizard_text.back, ButtonLook::Secondary, true).clicked()
            {
                self.page = previous_page;
                self.failed_save = None;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                match self.page.next(permission_pages) {
                    Some(next_page) => {
                        if main_button(ui, setup_wizard_text.next, ButtonLook::Primary, can_go_on).clicked() {
                            self.go_on(next_page);
                        }
                    }
                    None if self.page == SetupPage::FirstTry => {
                        // The first try has no controls: everything was saved
                        // before it.
                        if main_button(ui, setup_wizard_text.finish, ButtonLook::Primary, true).clicked() {
                            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                        }
                    }
                    // Only the restart leaves the page that grants screen
                    // recording.
                    None => {
                        main_button(ui, setup_wizard_text.next, ButtonLook::Primary, false);
                    }
                }
                let failure_message =
                    self.failed_save.as_ref().and_then(|save_outcome| save_outcome.failure_message(text));
                if let Some(failure_message) = failure_message {
                    status_line(ui, StatusTone::Failure, &failure_message);
                }
            });
        });
    }
}
