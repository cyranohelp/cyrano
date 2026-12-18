/// What `AiSupportSession` told the helper of a scripted helper call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelperCallReply {
    Ringing,
    Declined,
    Busy,
    NotAnswered,
    /// It opened the remote support session that answers the helper call.
    Answered,
}
