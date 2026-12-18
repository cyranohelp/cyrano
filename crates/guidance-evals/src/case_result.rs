use crate::turn_result::TurnResult;

/// One repetition of a case by one model.
pub(crate) struct CaseResult {
    pub(crate) model: String,
    pub(crate) eval_name: String,
    pub(crate) case_name: String,
    pub(crate) repetition: usize,
    /// The turns played, up to the first that failed.
    pub(crate) turn_results: Vec<TurnResult>,
}

impl CaseResult {
    pub(crate) fn passed(&self) -> bool {
        self.turn_results.iter().all(|turn_result| turn_result.turn_grade.passed())
    }

    /// Why the case failed, with its turn after the first, or none when it
    /// passed.
    pub(crate) fn failure(&self) -> Option<String> {
        self.turn_results.iter().enumerate().find_map(|(turn_index, turn_result)| {
            let failure = turn_result.turn_grade.failure.as_ref()?;
            Some(if turn_index == 0 { failure.clone() } else { format!("turn {}: {failure}", turn_index + 1) })
        })
    }
}
