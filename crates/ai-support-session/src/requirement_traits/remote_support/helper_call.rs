use crate::{Helper, RemoteSupportSession};

/// A helper's call to the user from the support app: an invitation to a
/// remote support session, which opens only if the user answers it. Each
/// reply to the helper that ends it takes it, as the helper call is then
/// over for them.
pub trait HelperCall: Send {
    /// The helper who calls, with the name and photo that the desktop app
    /// keeps for them: never anything that the helper call carried.
    fn helper(&self) -> Helper;

    /// Whether the helper hung up.
    fn hung_up(&self) -> bool;

    /// Tells the helper that it rings.
    fn ring(&self);

    /// Tells the helper that the user declined it.
    fn decline(self: Box<Self>);

    /// Tells the helper that the user is busy, and that it does not ring:
    /// the desktop app listens, transcribes, looks or checks, another
    /// helper's helper call rings, or a remote support session connects or
    /// is connected. Or that it rings no more, as the user pressed the
    /// shortcut while it rang.
    fn refuse_as_busy(self: Box<Self>);

    /// Tells the helper that it rang without an answer.
    fn report_not_answered(self: Box<Self>);

    /// Opens the remote support session that answers it, which the
    /// helper's support app that called joins at once. It returns at once;
    /// the remote support session's state says how it goes.
    fn answer(self: Box<Self>) -> Box<dyn RemoteSupportSession>;
}
