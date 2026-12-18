use std::time::Duration;

use crate::ManualStep;
use crate::logic::activity::Activity;
use crate::logic::click_step_activity::ClickStepActivity;
use crate::logic::indication::IndicationActivity;

/// The step or the indication that a helper call rings in place of: a user
/// stuck at it is the one who phones the helper. It stands still while the
/// helper call rings: nothing advances it, so it watches no click and its
/// time does not run. It shows again, as it was, unless the user answers or
/// presses the shortcut, which end its AI support session.
pub(crate) enum InterruptedGuidance {
    ClickStep(ClickStepActivity),
    ManualStep { number: u32, step: ManualStep },
    Indication(IndicationActivity),
}

impl InterruptedGuidance {
    /// Shows the step or the indication again, after it stood still for
    /// `stood_still_for`. The ringing silenced the voice, which says it
    /// again only as it would have: at a click step's next repeat, or as
    /// the panel shows a page of the indication.
    pub(crate) fn resume(self, stood_still_for: Duration) -> Activity {
        match self {
            InterruptedGuidance::ClickStep(click_step_activity) => click_step_activity.resume(stood_still_for),
            InterruptedGuidance::ManualStep { number, step } => Activity::ManualStep { number, step },
            InterruptedGuidance::Indication(indication_activity) => indication_activity.resume(),
        }
    }
}
