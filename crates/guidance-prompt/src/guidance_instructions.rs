use cyrano_ai_support_session::Language;

use crate::example_phrases::ExamplePhrases;
use crate::{Desktop, TargetConvention};

/// The instructions for an AI support session on `desktop`, whose user speaks
/// `language`, for a model that gives targets by `target_convention`: the
/// template with each of its words in braces replaced. A word in braces that
/// is not one of them stays as written.
pub fn guidance_instructions(
    template: &str,
    desktop: Desktop,
    language: Language,
    target_convention: TargetConvention,
) -> String {
    let desktop_description = match desktop {
        Desktop::Macos => "macOS, with a mouse or a trackpad",
        Desktop::Linux => "Ubuntu with the XFCE desktop, with a mouse",
        Desktop::Windows => "Windows 11, with a mouse or a touchpad",
    };
    let example_phrases = ExamplePhrases::of(language);
    // The model writes in the request's language, which may not be the
    // desktop app's, so it is given the form of each.
    let instruction_forms = Language::ALL
        .map(|form_language| {
            let form_phrases = ExamplePhrases::of(form_language);
            format!("{} in {}", form_phrases.instruction_form, form_phrases.language_name)
        })
        .join(", ");
    let [first_click, second_click] = example_phrases.click_instructions;
    let (open_quote, close_quote) = example_phrases.label_quotes;
    let replacements = [
        ("{desktop}", desktop_description),
        ("{language_name}", example_phrases.language_name),
        ("{instruction_forms}", &instruction_forms),
        ("{open_quote}", open_quote),
        ("{close_quote}", close_quote),
        ("{first_click}", first_click),
        ("{second_click}", second_click),
        ("{manual}", example_phrases.manual_instruction),
        ("{show}", example_phrases.show_instruction),
        ("{step_detail}", example_phrases.step_detail),
        ("{show_detail}", example_phrases.show_detail),
        ("{done_message}", example_phrases.done_message),
        ("{area_show}", example_phrases.area_show),
        ("{area_show_detail}", example_phrases.area_show_detail),
        ("{suggested_action_label}", example_phrases.suggested_action_label),
        ("{suggested_action_question}", example_phrases.suggested_action_question),
        ("{suggested_action_request}", example_phrases.suggested_action_request),
        ("{caution_detail}", example_phrases.caution_detail),
        ("{session_summary}", example_phrases.session_summary),
        ("{target_convention}", target_convention.instructions_text()),
    ];
    replacements.iter().fold(template.to_string(), |instructions, (placeholder, replacement)| {
        instructions.replace(placeholder, replacement)
    })
}

#[cfg(test)]
mod tests {
    use cyrano_configuration::GuidanceInstructions;

    use super::*;

    #[test]
    fn the_default_template_names_the_platform_and_the_language() {
        // Exercise
        let instructions = guidance_instructions(
            GuidanceInstructions::DEFAULT,
            Desktop::Macos,
            Language::Lithuanian,
            TargetConvention::ImagePixels,
        );

        // Verify
        assert!(instructions.contains("They use macOS, with a mouse or a trackpad."));
        assert!(instructions.contains("or is too short to tell, write in Lithuanian."));
    }

    #[test]
    fn the_default_template_names_windows_on_windows() {
        // Exercise
        let instructions = guidance_instructions(
            GuidanceInstructions::DEFAULT,
            Desktop::Windows,
            Language::English,
            TargetConvention::ImagePixels,
        );

        // Verify
        assert!(instructions.contains("They use Windows 11, with a mouse or a touchpad."), "{instructions}");
    }

    #[test]
    fn the_default_template_gives_the_instruction_form_of_every_language() {
        // Exercise
        let instructions = guidance_instructions(
            GuidanceInstructions::DEFAULT,
            Desktop::Linux,
            Language::English,
            TargetConvention::ImagePixels,
        );

        // Verify
        assert!(
            instructions.contains(
                "the second person singular imperative in Italian, the imperative in English, \
                 the polite plural imperative in Lithuanian"
            ),
            "{instructions}"
        );
    }

    #[test]
    fn the_default_template_leaves_no_word_in_braces() {
        // Exercise
        let instructions = guidance_instructions(
            GuidanceInstructions::DEFAULT,
            Desktop::Linux,
            Language::Italian,
            TargetConvention::ImagePixels,
        );

        // Verify
        assert!(!instructions.contains('{'), "{instructions}");
    }

    #[test]
    fn an_unknown_word_in_braces_stays_as_written() {
        // Exercise
        let instructions = guidance_instructions(
            "Speak {language_name} {mood}.",
            Desktop::Linux,
            Language::English,
            TargetConvention::ImagePixels,
        );

        // Verify
        assert_eq!(instructions, "Speak English {mood}.");
    }

    #[test]
    fn the_thousandths_convention_asks_for_targets_in_thousandths() {
        // Exercise
        let instructions = guidance_instructions(
            "Target convention: {target_convention}",
            Desktop::Linux,
            Language::English,
            TargetConvention::Thousandths,
        );

        // Verify
        assert!(instructions.contains("in thousandths of the screenshot's size"), "{instructions}");
    }
}
