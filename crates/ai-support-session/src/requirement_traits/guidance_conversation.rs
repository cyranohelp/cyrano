use crate::{GuidanceInLanguage, GuidanceQuery, Pending, RequirementError};

/// The guidance model's conversation during one AI support session: every query and
/// answer so far, which the model sees with each new query.
///
/// Its answer is an untrusted boundary: the implementation parses it into
/// [`Guidance`](crate::Guidance), with targets in the query screenshot's pixels, and the
/// language the model wrote it in, which the AI support session speaks from then on. A
/// query joins
/// the conversation only with its parsed answer, so after a failure the same
/// query can be sent again.
pub trait GuidanceConversation: Send {
    fn request_guidance(
        &mut self,
        guidance_query: GuidanceQuery,
    ) -> Pending<Result<GuidanceInLanguage, RequirementError>>;

    /// Tells the conversation that the user did the step that completes the
    /// request, after which the AI support session ends without another
    /// query: nothing else tells it that its last step was done.
    fn note_request_completed(&mut self);
}
