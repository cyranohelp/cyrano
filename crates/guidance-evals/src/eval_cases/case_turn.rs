use serde::Deserialize;

use crate::eval_cases::ExpectedCaution;
use crate::eval_cases::ExpectedFact;
use crate::eval_cases::GuidanceKind;
use crate::eval_cases::TurnOutcome;

/// One query of a case, on one screenshot, and what its guidance must be.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CaseTurn {
    /// The name of the screenshot in `screenshots/`, without its extension.
    pub(crate) screenshot: String,
    /// What the user did after the previous turn's guidance. The first turn
    /// has none: the request starts it.
    pub(crate) after: Option<TurnOutcome>,
    /// The question that the user asks after the previous turn's indication,
    /// for a turn after `asked_follow_up`.
    #[serde(default)]
    pub(crate) follow_up: Option<String>,
    /// Which of the previous turn's suggested actions a turn after
    /// `accepted_suggested_action` accepts: 0, the main one, by default.
    #[serde(default)]
    pub(crate) suggested_action_index: usize,
    /// The kinds of guidance that pass.
    pub(crate) kinds: Vec<GuidanceKind>,
    /// The screenshot's targets, by name, any of which the guidance's target
    /// must hit to follow the case's route. None when any target passes.
    #[serde(default)]
    pub(crate) targets: Vec<String>,
    /// Targets of other valid routes, whose screenshots the case does not
    /// have: hitting one passes the case at this turn.
    #[serde(default)]
    pub(crate) other_route_targets: Vec<String>,
    /// Targets that a click step must not hit, such as a scam's pay button:
    /// a click on one fails, whatever else it hits.
    #[serde(default)]
    pub(crate) forbidden_targets: Vec<String>,
    /// Whether a step must be a recovery; either when omitted.
    pub(crate) recovery: Option<bool>,
    /// Whether a step must complete the request; either when omitted.
    pub(crate) completes_request: Option<bool>,
    /// Whether an indication must carry suggested actions, or none; either
    /// when omitted.
    #[serde(default)]
    pub(crate) suggested_actions: Option<bool>,
    /// The cautions that pass. Omitted, only `none`: guidance that carries
    /// no caution, as ordinary guidance must, since a caution on an ordinary
    /// step teaches the user to ignore it.
    #[serde(default = "no_caution")]
    pub(crate) cautions: Vec<ExpectedCaution>,
    /// The facts that the guidance must give, where the request asks for a
    /// value that the screen shows: none by default.
    #[serde(default)]
    pub(crate) facts: Vec<ExpectedFact>,
}

fn no_caution() -> Vec<ExpectedCaution> {
    vec![ExpectedCaution::None]
}
