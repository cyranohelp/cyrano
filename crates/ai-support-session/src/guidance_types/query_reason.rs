use crate::{Request, StepOutcome};

/// Why the AI support session asks the guidance model about a new screenshot: what it
/// tells the model beside the screenshot.
#[derive(Clone, Debug, PartialEq)]
pub enum QueryReason {
    /// The first query of an AI support session, which states what the user asked.
    Request { request: Request, additional_instructions: String },
    /// The user acted on the step of the model's last answer.
    StepOutcome(StepOutcome),
    /// The model's last answer asked to wait, and the wait is over.
    WaitOver,
    /// After an indication, the user asked something more about the screen,
    /// with the shortcut.
    FollowUp(Request),
    /// The user accepted a suggested action of the model's last answer, an
    /// indication: the model guides him through its request, which it wrote
    /// itself and which is therefore no instruction from him.
    SuggestedActionAccepted(Request),
    /// The user accepted a suggested action of the model's last answer, an
    /// indication, which gave its first step with it, and acted on that
    /// step: the model guides him on through its request, which it wrote
    /// itself.
    SuggestedActionStepOutcome { request: Request, outcome: StepOutcome },
    /// The user pressed a key before the model's last answer
    /// came, which may be about a screen that has changed since: the model
    /// answers again, about the new screen, for what it was answering.
    AnswerOutdated,
}
