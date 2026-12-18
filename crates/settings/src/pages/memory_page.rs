use std::time::SystemTime;

use cyrano_configuration::MemoryPeriod;
use cyrano_memory::RememberedAiSupportSession;
use cyrano_theme::{INK, RAISED, SECONDARY_TEXT, TEXT};
use eframe::egui::{CornerRadius, Frame, Label, Margin, RichText, ScrollArea, Stroke, Ui};

use crate::settings_app::SettingsApp;
use crate::settings_theme::{CONTROL_RADIUS, OUTLINE_WIDTH, SETTINGS_FORM_LOOK};
use crate::text::{MemoryPageText, SettingsText};
use crate::widgets::{ButtonLook, TileLook, choice_tiles, form_row, settings_button};

const MEMORY_PERIOD_TILE_LOOK: TileLook = TileLook { bold: false, radio_button: false, centred: true };
/// What the memory holds: a box as tall as the canvas draws it, which holds
/// some seven lines of text inside its margins and scrolls beyond them.
const CONTENTS_HEIGHT: f32 = 184.0;
/// The box's text, smaller than a field's, and its lines, one and a half
/// times as tall, as the canvas draws them.
const CONTENTS_TEXT_SIZE: f32 = 15.0;
const CONTENTS_LINE_HEIGHT: f32 = 22.5;
/// The question that asks, in place, to confirm forgetting everything.
const QUESTION_SIZE: f32 = 16.0;
const CONTENTS_MARGIN: Margin = Margin::symmetric(16, 14);
/// Between two remembered AI support sessions, which each take several
/// lines: enough to tell them apart.
const PARAGRAPH_SPACING: f32 = 12.0;
/// Between an AI support session's age and how it ended.
const AGE_SEPARATOR: &str = " · ";

impl SettingsApp {
    /// For how long the memory keeps each AI support session, which the
    /// save bar saves, and what it remembers, read only, with the button
    /// that forgets everything at once, once confirmed in place.
    pub(crate) fn memory_page(&mut self, ui: &mut Ui, text: &SettingsText) {
        let memory_text = text.memory;
        form_row(ui, &SETTINGS_FORM_LOOK, memory_text.memory_period_label, |ui| {
            choice_tiles(
                ui,
                &mut self.form.configuration_file.memory_days,
                self.saved_form.configuration_file.memory_days,
                &MemoryPeriod::ALL,
                |memory_period| memory_period_name(memory_period, memory_text).to_string(),
                &MEMORY_PERIOD_TILE_LOOK,
            );
        });
        form_row(ui, &SETTINGS_FORM_LOOK, memory_text.contents_label, |ui| {
            let contents = self.memory_contents(memory_text);
            contents_box(ui, &contents);
            if self.memory.asking_to_forget {
                ui.add(Label::new(RichText::new(memory_text.forget_question).size(QUESTION_SIZE).color(TEXT)).wrap());
                ui.horizontal(|ui| {
                    if settings_button(ui, memory_text.confirm_forget, ButtonLook::Danger, true).clicked() {
                        self.memory.forget_everything();
                    }
                    if settings_button(ui, memory_text.cancel, ButtonLook::Secondary, true).clicked() {
                        self.memory.asking_to_forget = false;
                    }
                });
            } else if self.memory.has_records
                && settings_button(ui, memory_text.forget_everything, ButtonLook::Danger, true).clicked()
            {
                self.memory.asking_to_forget = true;
            }
        });
    }

    /// Each remembered AI support session as a paragraph of its own, or that
    /// the memory holds none. Nothing when it could not be read: the page's
    /// message says so.
    fn memory_contents(&self, memory_text: &MemoryPageText) -> Vec<String> {
        match &self.memory.remembered_ai_support_sessions {
            Ok(remembered_ai_support_sessions) if remembered_ai_support_sessions.is_empty() => {
                vec![memory_text.nothing_remembered.to_string()]
            }
            Ok(remembered_ai_support_sessions) => remembered_ai_support_sessions
                .iter()
                .map(|remembered_ai_support_session| {
                    remembered_ai_support_session_text(remembered_ai_support_session, self.memory.read_at, memory_text)
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }
}

/// What the box shows of `remembered_ai_support_session`, as of `read_at`:
/// a line with its age and how it ended, then a line for each thing that the
/// user asked, in their own words, between quotation marks, then its session
/// summary.
fn remembered_ai_support_session_text(
    remembered_ai_support_session: &RememberedAiSupportSession,
    read_at: SystemTime,
    memory_text: &MemoryPageText,
) -> String {
    let mut lines = vec![(memory_text.ai_support_session_age)(remembered_ai_support_session.age(read_at))];
    if let Some(ai_support_session_ending) = remembered_ai_support_session.ending {
        lines[0] = format!("{}{AGE_SEPARATOR}{}", lines[0], memory_text.ending(ai_support_session_ending));
    }
    let (opening_quote, closing_quote) = memory_text.request_quotes;
    lines.extend(
        remembered_ai_support_session.requests.iter().map(|request| format!("{opening_quote}{request}{closing_quote}")),
    );
    if let Some(session_summary) = &remembered_ai_support_session.session_summary {
        lines.push(session_summary.split_whitespace().collect::<Vec<&str>>().join(" "));
    }
    lines.join("\n")
}

/// The box that shows `paragraphs`, read only: darker than a field, as text
/// that cannot be edited.
fn contents_box(ui: &mut Ui, paragraphs: &[String]) {
    Frame::new()
        .fill(INK)
        .stroke(Stroke::new(OUTLINE_WIDTH, RAISED))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .inner_margin(CONTENTS_MARGIN)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let inner_height = CONTENTS_HEIGHT - f32::from(CONTENTS_MARGIN.top + CONTENTS_MARGIN.bottom);
            ui.set_height(inner_height);
            ScrollArea::vertical().max_height(inner_height).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = PARAGRAPH_SPACING;
                for paragraph in paragraphs {
                    ui.add(
                        Label::new(
                            RichText::new(paragraph)
                                .size(CONTENTS_TEXT_SIZE)
                                .line_height(Some(CONTENTS_LINE_HEIGHT))
                                .color(SECONDARY_TEXT),
                        )
                        .wrap(),
                    );
                }
            });
        });
}

fn memory_period_name(memory_period: MemoryPeriod, memory_text: &MemoryPageText) -> &'static str {
    match memory_period {
        MemoryPeriod::OneDay => memory_text.one_day,
        MemoryPeriod::SevenDays => memory_text.seven_days,
        MemoryPeriod::ThirtyDays => memory_text.thirty_days,
        MemoryPeriod::Never => memory_text.never,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use cyrano_configuration::Language;
    use cyrano_memory::AiSupportSessionEnding;

    use super::*;

    #[test]
    fn a_remembered_ai_support_session_shows_its_age_its_ending_its_requests_and_its_session_summary() {
        // Setup SUT
        let read_at = SystemTime::now();
        let remembered_ai_support_session = RememberedAiSupportSession {
            started_at: read_at - Duration::from_secs(3 * 60 * 60),
            requests: vec!["I want to print the bill".to_string(), "And in colour?".to_string()],
            ending: Some(AiSupportSessionEnding::Done),
            session_summary: Some("In Preview you printed\nthe November bill.".to_string()),
        };

        // Exercise
        let text = remembered_ai_support_session_text(
            &remembered_ai_support_session,
            read_at,
            SettingsText::of(Language::English).memory,
        );

        // Verify
        assert_eq!(
            text,
            "3 hours ago · Done\n“I want to print the bill”\n“And in colour?”\nIn Preview you printed the November bill."
        );
    }

    #[test]
    fn a_remembered_ai_support_session_with_a_session_summary_alone_shows_it_under_its_age() {
        // Setup SUT
        let read_at = SystemTime::now();
        let remembered_ai_support_session = RememberedAiSupportSession {
            started_at: read_at - Duration::from_secs(3 * 60 * 60),
            requests: Vec::new(),
            ending: None,
            session_summary: Some("In Preview you printed the November bill.".to_string()),
        };

        // Exercise
        let text = remembered_ai_support_session_text(
            &remembered_ai_support_session,
            read_at,
            SettingsText::of(Language::English).memory,
        );

        // Verify
        assert_eq!(text, "3 hours ago\nIn Preview you printed the November bill.");
    }
}
