use cyrano_ai_support_session::Language;

use crate::grading::guidance_language;

/// Grades the session summary that the memory keeps after a turn: there
/// must be one, in the request's `language` when the detection is sure of
/// it. Returns why it fails.
pub(crate) fn grade_session_summary(language: Language, session_summary: Option<&str>) -> Option<String> {
    let Some(session_summary) = session_summary else {
        return Some("no session summary".to_string());
    };
    guidance_language(session_summary, language, &[])
        .filter(|summary_language| *summary_language != language)
        .map(|summary_language| format!("session summary in {summary_language:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_without_a_session_summary_fails() {
        // Exercise and verify
        assert_eq!(grade_session_summary(Language::Italian, None), Some("no session summary".to_string()));
    }

    #[test]
    fn a_session_summary_surely_in_another_language_fails() {
        // Exercise
        let failure = grade_session_summary(
            Language::Italian,
            Some("The user asked whether the email about a fine was genuine: it is likely a scam."),
        );

        // Verify
        assert_eq!(failure, Some("session summary in English".to_string()));
    }

    #[test]
    fn a_session_summary_in_the_request_language_passes() {
        // Exercise
        let failure = grade_session_summary(
            Language::Italian,
            Some("Ha chiesto se l'email della multa era vera: è probabilmente una truffa."),
        );

        // Verify
        assert_eq!(failure, None);
    }
}
