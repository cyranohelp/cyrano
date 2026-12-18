use crate::HelperCall;

/// Receives the helper calls of the helpers who have their support key. The
/// helper call itself opens the remote support session that answers it.
pub trait HelperCallReceiver: Send {
    /// The next helper call that came since the last one taken, if any. It
    /// returns at once.
    fn next_helper_call(&self) -> Option<Box<dyn HelperCall>>;
}
