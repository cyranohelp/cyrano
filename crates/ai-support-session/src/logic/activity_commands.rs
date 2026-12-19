use crate::logic::activity::Activity;
use crate::logic::handle_click_during_look::handle_click_during_look;
use crate::logic::indication::IndicationPage;
use crate::logic::retry::retry;
use crate::logic::{Context, checking, listening, transitions};
use crate::{Command, Step, StepOutcome};

impl Activity {
    pub(crate) fn handle(self, command: Command, context: &mut Context) -> Activity {
        match command {
            Command::StartAiSupportSession => self.start_ai_support_session(context),
            Command::FinishSpeaking => match self {
                Activity::Listening(listening) => listening::finish(listening, context),
                other_activity @ (Activity::Idle
                | Activity::Transcribing(_)
                | Activity::NotHeard
                | Activity::AwaitingGuidance { .. }
                | Activity::ClickStep(_)
                | Activity::ManualStep { .. }
                | Activity::Indication(_)
                | Activity::Hiding { .. }
                | Activity::Settling(_)
                | Activity::WaitingToLook { .. }
                | Activity::Done { .. }
                | Activity::CannotHelp
                | Activity::RemoteSupportSession(_)
                | Activity::HelperCall(_)
                | Activity::MissedCall { .. }
                | Activity::UpdateOffer
                | Activity::Problem { .. }) => other_activity,
            },
            Command::Cancel => match self {
                Activity::Idle => Activity::Idle,
                // Only answering or declining ends the ringing, only ending
                // ends a remote support session, and only installing or
                // leaving for later ends an update offer.
                unchanged_activity @ (Activity::HelperCall(_)
                | Activity::RemoteSupportSession(_)
                | Activity::UpdateOffer) => unchanged_activity,
                Activity::Listening(_)
                | Activity::Transcribing(_)
                | Activity::NotHeard
                | Activity::AwaitingGuidance { .. }
                | Activity::ClickStep(_)
                | Activity::ManualStep { .. }
                | Activity::Indication(_)
                | Activity::Hiding { .. }
                | Activity::Settling(_)
                | Activity::WaitingToLook { .. }
                | Activity::Done { .. }
                | Activity::CannotHelp
                | Activity::MissedCall { .. }
                | Activity::Problem { .. } => transitions::stop_speaking_and_return_to_idle(context),
            },
            Command::Retry => retry(self, context),
            Command::Repeat => match self {
                Activity::ClickStep(click_step_activity) => click_step_activity.repeat(context),
                Activity::ManualStep { number, step } => {
                    transitions::speak_manual_step(&step, context);
                    Activity::ManualStep { number, step }
                }
                Activity::Indication(indication_activity) => indication_activity.repeat(context),
                other_activity @ (Activity::Idle
                | Activity::Listening(_)
                | Activity::Transcribing(_)
                | Activity::NotHeard
                | Activity::AwaitingGuidance { .. }
                | Activity::Hiding { .. }
                | Activity::Settling(_)
                | Activity::WaitingToLook { .. }
                | Activity::Done { .. }
                | Activity::CannotHelp
                | Activity::RemoteSupportSession(_)
                | Activity::HelperCall(_)
                | Activity::MissedCall { .. }
                | Activity::UpdateOffer
                | Activity::Problem { .. }) => other_activity,
            },
            Command::Next => match self {
                Activity::ManualStep { step, .. } => {
                    let completes_request = step.completes_request;
                    context.record.record_outcome(Step::Manual(step), StepOutcome::PressedNext);
                    // The step is done: the hint to press the button is said
                    // no more.
                    context.stop_speaking();
                    if completes_request { transitions::complete_request(context) } else { checking::begin(context) }
                }
                Activity::ClickStep(click_step_activity) => click_step_activity.press_next(context),
                other_activity @ (Activity::Idle
                | Activity::Listening(_)
                | Activity::Transcribing(_)
                | Activity::NotHeard
                | Activity::AwaitingGuidance { .. }
                | Activity::Indication(_)
                | Activity::Hiding { .. }
                | Activity::Settling(_)
                | Activity::WaitingToLook { .. }
                | Activity::Done { .. }
                | Activity::CannotHelp
                | Activity::RemoteSupportSession(_)
                | Activity::HelperCall(_)
                | Activity::MissedCall { .. }
                | Activity::UpdateOffer
                | Activity::Problem { .. }) => other_activity,
            },
            Command::ClickDuringLook => handle_click_during_look(self, context),
            Command::Close => match self {
                Activity::Done { .. }
                | Activity::Indication(_)
                | Activity::CannotHelp
                | Activity::MissedCall { .. }
                | Activity::Problem { .. } => transitions::stop_speaking_and_return_to_idle(context),
                Activity::RemoteSupportSession(remote_support_session_activity) => {
                    remote_support_session_activity.close(context)
                }
                other_activity @ (Activity::Idle
                | Activity::Listening(_)
                | Activity::Transcribing(_)
                | Activity::NotHeard
                | Activity::AwaitingGuidance { .. }
                | Activity::ClickStep(_)
                | Activity::ManualStep { .. }
                | Activity::Hiding { .. }
                | Activity::Settling(_)
                | Activity::WaitingToLook { .. }
                | Activity::HelperCall(_)
                | Activity::UpdateOffer) => other_activity,
            },
            Command::AcceptSuggestedAction { index } => match self {
                Activity::Indication(indication_activity) => {
                    indication_activity.accept_suggested_action(index, context)
                }
                other_activity @ (Activity::Idle
                | Activity::Listening(_)
                | Activity::Transcribing(_)
                | Activity::NotHeard
                | Activity::AwaitingGuidance { .. }
                | Activity::ClickStep(_)
                | Activity::ManualStep { .. }
                | Activity::Hiding { .. }
                | Activity::Settling(_)
                | Activity::WaitingToLook { .. }
                | Activity::Done { .. }
                | Activity::CannotHelp
                | Activity::RemoteSupportSession(_)
                | Activity::HelperCall(_)
                | Activity::MissedCall { .. }
                | Activity::UpdateOffer
                | Activity::Problem { .. }) => other_activity,
            },
            Command::ShowIndicationPage { detail_page, page_index, page_count } => match self {
                Activity::Indication(indication_activity) => {
                    indication_activity.show_page(IndicationPage { detail_page, page_index, page_count }, context)
                }
                other_activity @ (Activity::Idle
                | Activity::Listening(_)
                | Activity::Transcribing(_)
                | Activity::NotHeard
                | Activity::AwaitingGuidance { .. }
                | Activity::ClickStep(_)
                | Activity::ManualStep { .. }
                | Activity::Hiding { .. }
                | Activity::Settling(_)
                | Activity::WaitingToLook { .. }
                | Activity::Done { .. }
                | Activity::CannotHelp
                | Activity::RemoteSupportSession(_)
                | Activity::HelperCall(_)
                | Activity::MissedCall { .. }
                | Activity::UpdateOffer
                | Activity::Problem { .. }) => other_activity,
            },
            Command::SetPanelArea(panel_area) => {
                context.panel_area = Some(panel_area);
                self
            }
            Command::EndRemoteSupportSession => self.end_remote_support_session(context),
            Command::SetMicrophoneOn(microphone_on) => self.set_microphone_on(microphone_on),
            Command::AnswerHelperCall => self.answer_helper_call(context),
            Command::DeclineHelperCall => self.decline_helper_call(context),
            Command::InstallUpdate => self.install_update(context),
            Command::PostponeUpdate => self.postpone_update(context),
        }
    }
}
