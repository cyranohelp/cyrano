use std::time::Duration;

use crate::{SignalFromHelper, SignalToHelper};

/// The channel of one remote support session's signaling between the desktop
/// app and the helper's support app that made the helper call that it
/// answers: room messages through the relay server, which carry the remote
/// support session's ID.
///
/// The remote support session owns it on a thread of its own, which alone calls it.
pub trait RemoteSupportSessionSignaling: Send {
    fn send(&mut self, signal: SignalToHelper) -> Result<(), String>;

    /// The helper's next signal, waiting for it at most `timeout`:
    /// None when none came. An error means that no signal can come any more.
    fn receive(&mut self, timeout: Duration) -> Result<Option<SignalFromHelper>, String>;
}
