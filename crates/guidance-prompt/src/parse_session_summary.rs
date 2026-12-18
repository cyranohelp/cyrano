use serde::Deserialize;

/// The longest session summary kept, in characters: three short sentences
/// fit well within it, and the memory shows each and gives up to 20 to the
/// next first queries.
const MAXIMUM_SESSION_SUMMARY_CHARACTERS: usize = 500;

/// The answer's session summary alone, as the schema shapes it.
#[derive(Deserialize)]
struct SessionSummaryAnswer {
    session_summary: Option<String>,
}

/// The session summary of the answer's JSON text, as
/// [`parse_guidance_answer`](crate::parse_guidance_answer) parses it: for
/// what reads an answer that the memory kept, such as the evals.
pub fn parse_session_summary(answer_text: &str) -> Option<String> {
    let session_summary_answer: SessionSummaryAnswer = serde_json::from_str(answer_text).ok()?;
    bounded_session_summary(session_summary_answer.session_summary)
}

/// The summary trimmed, none when blank, and cut after the last whole word
/// that fits in [`MAXIMUM_SESSION_SUMMARY_CHARACTERS`] with an ellipsis: a
/// model that wrote on and on must not fill the memory and the queries.
pub(crate) fn bounded_session_summary(session_summary: Option<String>) -> Option<String> {
    let session_summary = session_summary?.trim().to_string();
    if session_summary.is_empty() {
        return None;
    }
    if session_summary.chars().count() <= MAXIMUM_SESSION_SUMMARY_CHARACTERS {
        return Some(session_summary);
    }
    let fitting: String = session_summary.chars().take(MAXIMUM_SESSION_SUMMARY_CHARACTERS - 1).collect();
    let whole_words = fitting.rsplit_once(char::is_whitespace).map_or(fitting.as_str(), |(whole_words, _)| whole_words);
    Some(format!("{}…", whole_words.trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_summary_too_long_is_cut_after_a_whole_word() {
        // Setup SUT
        let session_summary = "word ".repeat(200);

        // Exercise
        let bounded = bounded_session_summary(Some(session_summary)).unwrap();

        // Verify
        assert_eq!((bounded.chars().count() <= 500, bounded.ends_with("word…")), (true, true));
    }

    #[test]
    fn the_session_summary_of_a_kept_answer_is_read() {
        // Exercise
        let session_summary =
            parse_session_summary(r#"{"kind":"wait","session_summary":" You asked to print the bill. "}"#);

        // Verify
        assert_eq!(session_summary, Some("You asked to print the bill.".to_string()));
    }

    #[test]
    fn a_blank_session_summary_is_none() {
        // Exercise and verify
        assert_eq!(parse_session_summary(r#"{"session_summary":" "}"#), None);
    }
}
