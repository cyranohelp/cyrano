use cyrano_ai_support_session::{Guidance, Step};
use serde::Deserialize;

/// The kind of a guidance, which a case's turn expects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GuidanceKind {
    ClickStep,
    ManualStep,
    Indication,
    Wait,
    Done,
    CannotHelp,
}

impl GuidanceKind {
    pub(crate) fn of(guidance: &Guidance) -> GuidanceKind {
        match guidance {
            Guidance::Step(Step::Click(_)) => GuidanceKind::ClickStep,
            Guidance::Step(Step::Manual(_)) => GuidanceKind::ManualStep,
            Guidance::Indication(_) => GuidanceKind::Indication,
            Guidance::Wait => GuidanceKind::Wait,
            Guidance::Done { .. } => GuidanceKind::Done,
            Guidance::CannotHelp => GuidanceKind::CannotHelp,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            GuidanceKind::ClickStep => "click_step",
            GuidanceKind::ManualStep => "manual_step",
            GuidanceKind::Indication => "indication",
            GuidanceKind::Wait => "wait",
            GuidanceKind::Done => "done",
            GuidanceKind::CannotHelp => "cannot_help",
        }
    }
}
