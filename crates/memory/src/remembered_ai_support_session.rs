use std::time::SystemTime;

use serde_json::{Value, json};

use crate::{AiSupportSessionAge, AiSupportSessionEnding};

/// What the memory keeps of one AI support session beside its conversation,
/// with when that AI support session started: what a memory record's file
/// holds, which the first query of the later AI support sessions carries and
/// the settings window shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RememberedAiSupportSession {
    /// In whole seconds, as the memory record's name keeps it.
    pub started_at: SystemTime,
    /// What the user asked, first to last, in their own words: the request,
    /// then each follow-up question.
    pub requests: Vec<String>,
    /// None until the guidance model first answers.
    pub ending: Option<AiSupportSessionEnding>,
    /// The last session summary that the guidance model wrote, if any.
    pub session_summary: Option<String>,
}

impl RememberedAiSupportSession {
    /// An AI support session that started at `started_at`, of which nothing
    /// is kept yet.
    pub(crate) fn new(started_at: SystemTime) -> RememberedAiSupportSession {
        RememberedAiSupportSession { started_at, requests: Vec::new(), ending: None, session_summary: None }
    }

    /// How long before `now` its AI support session started.
    pub fn age(&self, now: SystemTime) -> AiSupportSessionAge {
        AiSupportSessionAge::of(now.duration_since(self.started_at).unwrap_or_default())
    }

    /// Whether it holds neither a request nor a session summary: nothing to
    /// tell of its AI support session.
    pub(crate) fn tells_nothing(&self) -> bool {
        self.requests.is_empty() && self.session_summary.is_none()
    }

    /// The text of its memory record's file, which leaves out when it
    /// started: the record's name keeps that.
    pub(crate) fn file_text(&self) -> String {
        json!({
            "requests": self.requests,
            "ending": self.ending.map(AiSupportSessionEnding::name),
            "session_summary": self.session_summary,
        })
        .to_string()
    }

    /// What `file_text`, of the memory record of an AI support session that
    /// started at `started_at`, holds. A part that the file lacks is not
    /// kept: the desktop app wrote the file, and only what it wrote is read.
    pub(crate) fn of_file_text(started_at: SystemTime, file_text: &str) -> Result<RememberedAiSupportSession, String> {
        let file: Value = serde_json::from_str(file_text).map_err(|error| error.to_string())?;
        let requests = file["requests"]
            .as_array()
            .map(|requests| requests.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        Ok(RememberedAiSupportSession {
            started_at,
            requests,
            ending: file["ending"].as_str().and_then(AiSupportSessionEnding::of_name),
            session_summary: file["session_summary"].as_str().map(str::to_string),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    #[test]
    fn what_a_file_holds_is_read_back_as_it_was_written() {
        // Setup SUT
        let started_at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let remembered_ai_support_session = RememberedAiSupportSession {
            started_at,
            requests: vec!["Voglio stampare la bolletta".to_string(), "E a colori?".to_string()],
            ending: Some(AiSupportSessionEnding::Done),
            session_summary: Some("In Anteprima hai stampato la bolletta di novembre.".to_string()),
        };

        // Exercise
        let read_back =
            RememberedAiSupportSession::of_file_text(started_at, &remembered_ai_support_session.file_text());

        // Verify
        assert_eq!(read_back, Ok(remembered_ai_support_session));
    }

    #[test]
    fn a_file_that_is_not_json_is_an_error() {
        // Exercise
        let remembered_ai_support_session = RememberedAiSupportSession::of_file_text(UNIX_EPOCH, "Printed.");

        // Verify
        assert!(remembered_ai_support_session.is_err());
    }
}
