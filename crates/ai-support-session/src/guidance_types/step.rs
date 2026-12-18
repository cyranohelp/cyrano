use crate::{CautionLevel, ClickStep, ManualStep};

/// One instruction of an AI support session.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Click(ClickStep),
    Manual(ManualStep),
}

impl Step {
    pub fn recovery(&self) -> bool {
        match self {
            Step::Click(click_step) => click_step.recovery,
            Step::Manual(manual_step) => manual_step.recovery,
        }
    }

    pub fn instruction(&self) -> &str {
        match self {
            Step::Click(click_step) => &click_step.instruction,
            Step::Manual(manual_step) => &manual_step.instruction,
        }
    }

    pub fn caution_level(&self) -> Option<CautionLevel> {
        match self {
            Step::Click(click_step) => click_step.caution_level,
            Step::Manual(manual_step) => manual_step.caution_level,
        }
    }
}
