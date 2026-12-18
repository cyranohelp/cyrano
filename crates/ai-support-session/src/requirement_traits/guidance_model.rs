use crate::GuidanceConversation;

/// The vision language model that reads a screenshot and gives guidance.
pub trait GuidanceModel: Send {
    /// Starts the conversation of one AI support session, empty until its first query.
    fn start_conversation(&self) -> Box<dyn GuidanceConversation>;
}
