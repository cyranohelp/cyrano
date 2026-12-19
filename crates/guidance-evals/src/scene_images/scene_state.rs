use cyrano_ai_support_session::{Guidance, Phase, State, Step, Voice};

/// The state that the desktop app shows for `guidance` given on the
/// `turn_number`th screen of a case, as `transitions::apply_guidance` and
/// `state_of` in `cyrano-ai-support-session` make it, which this mirrors for
/// the benchmark's scene images: they are private to that crate. A step is
/// numbered as the turn, as the case's earlier turns are its steps; a click
/// step ends with the user's click, which the evals' Linux screens show; a wait
/// shows the check that follows it; and a done that is not announced shows
/// nothing, as the AI support session returns to idle.
pub(crate) fn scene_state(guidance: Guidance, turn_number: u32) -> State {
    let phase = match guidance {
        Guidance::Step(Step::Click(click_step)) => {
            Phase::ClickStep { number: turn_number, step: click_step, ends_with_next_button: false }
        }
        Guidance::Step(Step::Manual(manual_step)) => Phase::ManualStep { number: turn_number, step: manual_step },
        Guidance::Indication(indication) => Phase::Indication { indication },
        Guidance::Wait => Phase::Checking { told_to_wait: false, screenshot_taken: false },
        Guidance::Done { message, announce: true } => Phase::Done { message },
        Guidance::Done { announce: false, .. } => Phase::Idle,
        Guidance::CannotHelp => Phase::CannotHelp,
    };
    State { phase, voice: Voice::Silent, update_waiting: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_done_that_is_not_announced_shows_nothing() {
        // Exercise
        let state = scene_state(Guidance::Done { message: Some("Fatto".to_string()), announce: false }, 1);

        // Verify
        assert_eq!(state.phase, Phase::Idle);
    }

    #[test]
    fn a_wait_shows_the_check_that_follows_it() {
        // Exercise
        let state = scene_state(Guidance::Wait, 2);

        // Verify
        assert_eq!(state.phase, Phase::Checking { told_to_wait: false, screenshot_taken: false });
    }
}
