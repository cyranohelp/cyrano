use crate::{HelperVoice, PixelRect};

/// Where a remote support session is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RemoteSupportSessionState {
    /// The support app that made the helper call joins the remote support
    /// session that answers it, and the two connect.
    Connecting,
    /// The helper sees the screen and hears the user.
    Connected {
        /// What the helper points at, in the screenshot's pixels of the
        /// primary display: the rectangle that they drew, empty where they
        /// clicked, or `None` when they point nowhere.
        pointer: Option<PixelRect>,
        helper_voice: HelperVoice,
    },
    /// The two could not connect: without TURN, some networks cannot, and
    /// nothing connects without the relay server, nor when the support app
    /// that called does not join.
    NotConnected,
    /// The helper ended it, or the connection dropped.
    Ended,
}
