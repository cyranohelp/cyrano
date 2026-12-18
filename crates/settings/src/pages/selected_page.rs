use cyrano_configuration::Language;
use cyrano_theme::{SECONDARY_TEXT, SURFACE, TEXT};
use eframe::egui::{CornerRadius, Frame, Label, Margin, RichText, Sense, Stroke, Ui, Vec2};

use crate::settings_app::SettingsApp;
use crate::settings_page::SettingsPage;
use crate::settings_theme::{BODY_SIZE, OUTLINE_WIDTH, ROW_GAP, ROW_RADIUS};
use crate::text::SettingsText;
use crate::widgets::{LineIcon, StatusTone, tone_colour};

/// Between the title and the sentence under it, and that sentence's widest
/// line.
const DESCRIPTION_GAP: f32 = 14.0;
const DESCRIPTION_WIDTH: f32 = 560.0;
/// A framed message's icon, and its gap to the text.
const MESSAGE_ICON_SIZE: f32 = 24.0;
const MESSAGE_ICON_GAP: f32 = 12.0;

impl SettingsApp {
    /// The selected page's fields, under its title, with the sentence under
    /// the title first, of the pages that have one.
    pub(crate) fn page(&mut self, ui: &mut Ui, text: &SettingsText, language: Language) {
        if let Some(description) = self.selected_page.description(text) {
            ui.add_space(DESCRIPTION_GAP);
            ui.scope(|ui| {
                ui.set_max_width(DESCRIPTION_WIDTH);
                ui.add(Label::new(RichText::new(description).size(BODY_SIZE).color(SECONDARY_TEXT)).wrap());
            });
        }
        ui.add_space(24.0);
        ui.spacing_mut().item_spacing.y = ROW_GAP;
        let load_problems = match self.selected_page {
            SettingsPage::AiProvider | SettingsPage::Preferences => {
                Vec::from_iter(self.configuration_load_failed.then_some(text.configuration_load_problem))
            }
            SettingsPage::Permissions => Vec::new(),
            SettingsPage::Helpers => Vec::from_iter(self.helpers.helpers.is_err().then_some(text.helpers.load_problem)),
            SettingsPage::Memory => self.memory_load_problems(text),
            SettingsPage::Advanced => self.advanced_load_problems(text),
        };
        for load_problem in load_problems {
            framed_message(ui, StatusTone::Failure, load_problem);
        }
        match self.selected_page {
            SettingsPage::AiProvider => self.ai_provider_page(ui, text, language),
            SettingsPage::Preferences => self.preferences_page(ui, text),
            SettingsPage::Memory => self.memory_page(ui, text),
            SettingsPage::Helpers => self.helpers_page(ui, text),
            SettingsPage::Permissions => self.permissions_page(ui, text),
            SettingsPage::Advanced => self.advanced_page(ui, text),
        }
    }

    /// What the memory page could not read, or do: the configuration, whose
    /// memory period it shows, what the memory holds, and forgetting it.
    fn memory_load_problems(&self, text: &SettingsText) -> Vec<&'static str> {
        let mut load_problems = Vec::new();
        if self.configuration_load_failed {
            load_problems.push(text.configuration_load_problem);
        }
        if self.memory.remembered_ai_support_sessions.is_err() {
            load_problems.push(text.memory.load_problem);
        }
        if self.memory.forget_failed {
            load_problems.push(text.memory.forget_problem);
        }
        load_problems
    }

    /// What the advanced page could not read, in the order of its fields:
    /// the configuration, the guidance instructions, and the additional
    /// instructions, whose place the configuration says.
    fn advanced_load_problems(&self, text: &SettingsText) -> Vec<&'static str> {
        let mut load_problems = Vec::new();
        if self.configuration_load_failed {
            load_problems.push(text.configuration_load_problem);
        }
        if self.form.guidance_instructions.is_none() {
            load_problems.push(text.advanced.guidance_instructions_load_problem);
        }
        if self.configuration_load_failed {
            load_problems.push(text.advanced.additional_instructions_location_problem);
        } else if self.form.additional_instructions.is_none() {
            load_problems.push(text.advanced.additional_instructions_load_problem);
        }
        load_problems
    }
}

/// The design system's framed message, for what concerns the whole page:
/// a surface box with a border and an icon in the colour of `tone`, and
/// `text` in white.
fn framed_message(ui: &mut Ui, tone: StatusTone, text: &str) {
    let colour = tone_colour(tone);
    let icon = match tone {
        StatusTone::Success => LineIcon::TickRing,
        StatusTone::Failure => LineIcon::CrossRing,
        StatusTone::Info => LineIcon::InfoRing,
        StatusTone::Pending | StatusTone::Attention => LineIcon::AttentionRing,
    };
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(OUTLINE_WIDTH, colour))
        .corner_radius(CornerRadius::same(ROW_RADIUS))
        .inner_margin(Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = MESSAGE_ICON_GAP;
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(MESSAGE_ICON_SIZE), Sense::hover());
                icon.paint(ui.painter(), icon_rect, colour, 2.2);
                ui.add(Label::new(RichText::new(text).size(BODY_SIZE).color(TEXT)).wrap());
            });
        });
}
