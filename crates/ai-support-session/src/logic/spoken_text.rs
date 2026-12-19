//! Everything the AI support session says aloud, in each language. Italian and
//! Spanish address the user with "tu" and "tú"; Lithuanian, French, German
//! and Portuguese with the polite form, as is natural towards an older person;
//! Polish with the informal imperative, as Polish software does.

mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

use english::ENGLISH;
use french::FRENCH;
use german::GERMAN;
use italian::ITALIAN;
use lithuanian::LITHUANIAN;
use polish::POLISH;
use portuguese::PORTUGUESE;
use spanish::SPANISH;

use crate::{CautionLevel, Language, Problem, SuggestedAction};

/// What the AI support session says aloud in one language.
struct SpokenText {
    not_heard: &'static str,
    /// When the user clicks while the desktop app looks at the screen, which
    /// the click does not reach.
    still_looking: &'static str,
    cannot_help: &'static str,
    done: &'static str,
    /// Before a step or an indication with a caution but no detail, which
    /// would warn: the panel shows the caution's badge, the voice says this.
    caution_warning: &'static str,
    /// After a manual step: how to say that it is done, with the next button's
    /// label in place of `{next_button_label}`.
    manual_step_next_hint_template: &'static str,
    /// After a click step where the user's click cannot be seen: to press the
    /// next button once he has clicked, with its label in place of
    /// `{next_button_label}`. It calls it Cyrano's own button, since the
    /// step's target may bear the same label, as an installer's «Avanti»
    /// does.
    click_step_next_hint_template: &'static str,
    /// After an indication: its suggested actions' labels read as a
    /// question, the one in place of `{label}`, or the two in place of
    /// `{first}` and `{second}`.
    one_suggested_action_template: &'static str,
    two_suggested_actions_template: &'static str,
    /// Each problem: what happened, and what the user can do about it.
    allowance_exhausted: &'static str,
    desktop_app_outdated: &'static str,
    signed_out: &'static str,
    no_plan: &'static str,
    conversation_expired: &'static str,
    provider_key_refused: &'static str,
    reasoning_level_refused: &'static str,
    screen_not_shared: &'static str,
    other_screen_shared: &'static str,
    other: &'static str,
}

impl SpokenText {
    fn of(language: Language) -> &'static SpokenText {
        match language {
            Language::Italian => &ITALIAN,
            Language::English => &ENGLISH,
            Language::Lithuanian => &LITHUANIAN,
            Language::Spanish => &SPANISH,
            Language::French => &FRENCH,
            Language::German => &GERMAN,
            Language::Portuguese => &PORTUGUESE,
            Language::Polish => &POLISH,
        }
    }
}

pub(crate) fn not_heard(language: Language) -> &'static str {
    SpokenText::of(language).not_heard
}

pub(crate) fn still_looking(language: Language) -> &'static str {
    SpokenText::of(language).still_looking
}

/// What happened, and what the user can do about it. It names no button or
/// menu item, which the user interface shows in the desktop app's language.
pub(crate) fn problem(language: Language, problem: Problem) -> &'static str {
    let spoken_text = SpokenText::of(language);
    match problem {
        Problem::AllowanceExhausted => spoken_text.allowance_exhausted,
        Problem::DesktopAppOutdated => spoken_text.desktop_app_outdated,
        Problem::SignedOut => spoken_text.signed_out,
        Problem::NoPlan => spoken_text.no_plan,
        Problem::ConversationExpired => spoken_text.conversation_expired,
        Problem::ProviderKeyRefused => spoken_text.provider_key_refused,
        Problem::ReasoningLevelRefused => spoken_text.reasoning_level_refused,
        Problem::ScreenNotShared => spoken_text.screen_not_shared,
        Problem::OtherScreenShared => spoken_text.other_screen_shared,
        Problem::Other => spoken_text.other,
    }
}

/// That the desktop app cannot help, and that the user may ask another way.
pub(crate) fn cannot_help(language: Language) -> &'static str {
    SpokenText::of(language).cannot_help
}

/// A step's instruction, then its detail; with a caution, the detail first,
/// since it warns why the step deserves care, or, without a detail, the
/// caution's warning in `language`.
pub(crate) fn step(
    language: Language,
    instruction: &str,
    detail: Option<&str>,
    caution_level: Option<CautionLevel>,
) -> String {
    match (detail, caution_level) {
        (Some(detail), Some(_)) => format!("{} {}", sentence(detail), sentence(instruction)),
        (Some(detail), None) => text_and_detail(instruction, detail),
        (None, Some(_)) => with_caution_warning(language, instruction),
        (None, None) => sentence(instruction),
    }
}

/// `text` after the caution's warning in `language`, for a step or an
/// indication with a caution whose detail, which would warn, is missing.
fn with_caution_warning(language: Language, text: &str) -> String {
    format!("{} {}", SpokenText::of(language).caution_warning, sentence(text))
}

fn text_and_detail(text: &str, detail: &str) -> String {
    format!("{} {detail}", sentence(text))
}

/// The indication's text and its detail, or with a caution and no detail
/// the caution's warning before its text, then its suggested actions'
/// labels, read as a question in `language`.
pub(crate) fn indication(
    language: Language,
    text: &str,
    detail: Option<&str>,
    caution_level: Option<CautionLevel>,
    suggested_actions: &[SuggestedAction],
) -> String {
    let text_and_detail = match (detail, caution_level) {
        (Some(detail), _) => text_and_detail(text, detail),
        (None, Some(_)) => with_caution_warning(language, text),
        (None, None) => sentence(text),
    };
    with_suggested_actions_question(language, text_and_detail, suggested_actions)
}

/// A page of an indication: its part of the detail, after the indication's
/// text on the first page, then, on the last, `suggested_actions`' labels
/// read as a question in `language`. A first page without a detail is that
/// of an indication without one: with `caution_level`, the caution's warning
/// comes before its text.
pub(crate) fn indication_page(
    language: Language,
    text: Option<&str>,
    detail_page: Option<&str>,
    caution_level: Option<CautionLevel>,
    suggested_actions: &[SuggestedAction],
) -> String {
    let page = match (text, detail_page) {
        (Some(text), Some(detail_page)) => text_and_detail(text, detail_page),
        (Some(text), None) if caution_level.is_some() => with_caution_warning(language, text),
        (Some(text), None) => sentence(text),
        (None, Some(detail_page)) => detail_page.to_string(),
        (None, None) => String::new(),
    };
    with_suggested_actions_question(language, page, suggested_actions)
}

/// `said` and then `suggested_actions`' labels, read as a question in
/// `language`.
fn with_suggested_actions_question(language: Language, said: String, suggested_actions: &[SuggestedAction]) -> String {
    let spoken_text = SpokenText::of(language);
    // A label may be a sentence or a question of its own, which the
    // question that reads it opens and ends in its place.
    let label = |suggested_action: &SuggestedAction| {
        suggested_action
            .label
            .trim_start_matches(['¿', '¡'])
            .trim_end_matches(['.', '!', '?', '…', ':', ' ', '\u{a0}'])
            .to_string()
    };
    let question = match suggested_actions {
        [] => return said,
        [suggested_action] => spoken_text.one_suggested_action_template.replace("{label}", &label(suggested_action)),
        [first, second, ..] => spoken_text
            .two_suggested_actions_template
            .replace("{first}", &label(first))
            .replace("{second}", &label(second)),
    };
    format!("{} {question}", sentence(&said))
}

/// The step, then how to say that it is done: with the button labelled
/// `next_button_label`, as the panel shows it, whatever `language` is.
pub(crate) fn manual_step(
    language: Language,
    next_button_label: &str,
    instruction: &str,
    detail: Option<&str>,
    caution_level: Option<CautionLevel>,
) -> String {
    let next_hint_template = SpokenText::of(language).manual_step_next_hint_template;
    with_next_hint(step(language, instruction, detail, caution_level), next_hint_template, next_button_label)
}

/// A click step where the user's click cannot be seen: the step, then to
/// press the button labelled `next_button_label` once he has clicked, as
/// [`manual_step`] says it.
pub(crate) fn click_step_ending_with_next_button(
    language: Language,
    next_button_label: &str,
    instruction: &str,
    detail: Option<&str>,
    caution_level: Option<CautionLevel>,
) -> String {
    let next_hint_template = SpokenText::of(language).click_step_next_hint_template;
    with_next_hint(step(language, instruction, detail, caution_level), next_hint_template, next_button_label)
}

/// The hint alone that a click step now ends with the button labelled
/// `next_button_label`, once its instruction has been said: when the AI
/// support session stops seeing the user's clicks during the step.
pub(crate) fn click_step_next_hint(language: Language, next_button_label: &str) -> String {
    SpokenText::of(language).click_step_next_hint_template.replace("{next_button_label}", next_button_label)
}

fn with_next_hint(spoken_step: String, next_hint_template: &str, next_button_label: &str) -> String {
    format!("{} {}", sentence(&spoken_step), next_hint_template.replace("{next_button_label}", next_button_label))
}

pub(crate) fn done(language: Language, message: Option<&str>) -> String {
    let done = SpokenText::of(language).done;
    match message {
        Some(message) => format!("{done} {message}"),
        None => done.to_string(),
    }
}

/// Ends `text` with a full stop unless it already ends a sentence, so that the
/// voice pauses before what follows.
fn sentence(text: &str) -> String {
    if text.ends_with(['.', '!', '?', '…', ':']) { text.to_string() } else { format!("{text}.") }
}
