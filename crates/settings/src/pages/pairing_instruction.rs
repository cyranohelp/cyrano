use std::sync::Arc;

use cyrano_theme::{SECONDARY_TEXT, TEXT, Typeface};
use eframe::egui::text::LayoutJob;
use eframe::egui::{Galley, TextFormat, Ui};

use crate::settings_theme::BODY_SIZE;
use crate::text::SUPPORT_APP_ADDRESS;

/// A run of the instruction, in its own look.
#[derive(Clone, Debug, PartialEq, Eq)]
enum InstructionSection {
    /// In the secondary text's grey.
    Sentence(String),
    /// The support app's address, in bold, in the text's white, so that it
    /// can be read out.
    Address,
}

/// The instruction that `template` makes for the helper named `name`, laid
/// out to wrap within `wrap_width`, lines 1.35 times its size apart.
pub(crate) fn pairing_instruction(ui: &Ui, template: &str, name: &str, wrap_width: f32) -> Arc<Galley> {
    let line_height = Some(Typeface::line_height(BODY_SIZE));
    let sentence_format = TextFormat {
        font_id: Typeface::regular(BODY_SIZE),
        color: SECONDARY_TEXT,
        line_height,
        ..TextFormat::default()
    };
    let address_format =
        TextFormat { font_id: Typeface::bold(BODY_SIZE), color: TEXT, line_height, ..TextFormat::default() };
    let mut layout_job = LayoutJob::default();
    for instruction_section in instruction_sections(template, name) {
        match instruction_section {
            InstructionSection::Sentence(sentence) => layout_job.append(&sentence, 0.0, sentence_format.clone()),
            InstructionSection::Address => layout_job.append(SUPPORT_APP_ADDRESS, 0.0, address_format.clone()),
        }
    }
    layout_job.wrap.max_width = wrap_width;
    ui.painter().layout_job(layout_job)
}

/// `template`'s runs, in the order its language writes them, with `name`
/// for `{name}`. A name is never read as a placeholder: it replaces
/// `{name}` only after the template is split at `{address}`.
fn instruction_sections(template: &str, name: &str) -> Vec<InstructionSection> {
    let mut instruction_sections = Vec::new();
    for (index, sentence) in template.split("{address}").enumerate() {
        if index > 0 {
            instruction_sections.push(InstructionSection::Address);
        }
        if !sentence.is_empty() {
            instruction_sections.push(InstructionSection::Sentence(sentence.replace("{name}", name)));
        }
    }
    instruction_sections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_instruction_puts_the_address_where_the_template_has_it() {
        // Exercise
        let instruction_sections = instruction_sections("{name} opens {address} and types this code.", "Laura");

        // Verify
        assert_eq!(
            instruction_sections,
            vec![
                InstructionSection::Sentence("Laura opens ".to_string()),
                InstructionSection::Address,
                InstructionSection::Sentence(" and types this code.".to_string()),
            ]
        );
    }

    #[test]
    fn the_instruction_of_a_template_that_starts_with_the_address_starts_with_it() {
        // Exercise
        let instruction_sections = instruction_sections("{address}: {name} types this code.", "Laura");

        // Verify
        assert_eq!(
            instruction_sections,
            vec![InstructionSection::Address, InstructionSection::Sentence(": Laura types this code.".to_string())]
        );
    }

    #[test]
    fn a_name_that_looks_like_the_address_placeholder_stays_a_name() {
        // Exercise
        let instruction_sections = instruction_sections("{name} opens {address}.", "{address}");

        // Verify
        assert_eq!(
            instruction_sections,
            vec![
                InstructionSection::Sentence("{address} opens ".to_string()),
                InstructionSection::Address,
                InstructionSection::Sentence(".".to_string()),
            ]
        );
    }
}
