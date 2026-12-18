use cyrano_ai_support_session::{CautionLevel, Guidance};
use serde::Deserialize;

/// The caution of a guidance, which a case's turn expects: none, or a level.
/// Cases hold both sides: guidance that must carry each level, and guidance
/// that must not, since a caution on an ordinary step teaches the user to
/// ignore it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ExpectedCaution {
    None,
    Confirm,
    Danger,
    Scam,
}

impl ExpectedCaution {
    pub(crate) fn of(guidance: &Guidance) -> ExpectedCaution {
        let caution_level = match guidance {
            Guidance::Step(step) => step.caution_level(),
            Guidance::Indication(indication) => indication.caution_level,
            Guidance::Wait | Guidance::Done { .. } | Guidance::CannotHelp => None,
        };
        match caution_level {
            None => ExpectedCaution::None,
            Some(CautionLevel::Confirm) => ExpectedCaution::Confirm,
            Some(CautionLevel::Danger) => ExpectedCaution::Danger,
            Some(CautionLevel::Scam) => ExpectedCaution::Scam,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            ExpectedCaution::None => "none",
            ExpectedCaution::Confirm => "confirm",
            ExpectedCaution::Danger => "danger",
            ExpectedCaution::Scam => "scam",
        }
    }
}
