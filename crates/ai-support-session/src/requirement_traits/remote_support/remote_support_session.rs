use crate::RemoteSupportSessionState;

/// One remote support session, which ends when it is dropped.
pub trait RemoteSupportSession: Send {
    fn state(&self) -> RemoteSupportSessionState;

    /// Mutes or unmutes the user's microphone. Turning it on tries to open
    /// it again after it could not open.
    fn set_microphone_on(&self, on: bool);

    /// Whether the user's microphone opened the last time it was turned on,
    /// or has yet to be tried: not on a computer without one, nor when the
    /// system fails to open it. The helper then does not hear the user, and
    /// the remote support session goes on without their voice.
    fn microphone_available(&self) -> bool;
}
