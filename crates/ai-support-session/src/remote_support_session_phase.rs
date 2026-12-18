use crate::{HelperVoice, PixelRect};

/// Where a remote support session is, from answering the helper call that
/// opens it until the panel closes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RemoteSupportSessionPhase {
    /// The support app that called joins the remote support session, and the
    /// two connect.
    Connecting {
        /// As once connected.
        microphone_on: bool,
    },
    /// The helper sees the screen and hears the user.
    Connected {
        /// What the helper points at, in the screenshot's pixels: the
        /// rectangle that they drew, empty where they clicked, or `None`
        /// when they point nowhere, or the user has clicked since they
        /// pointed there.
        pointer: Option<PixelRect>,
        /// Whether the helper hears the user's microphone: not while the
        /// user has turned it off, nor while it could not open.
        microphone_on: bool,
        helper_voice: HelperVoice,
    },
    /// The two could not connect, as some networks cannot without TURN, or
    /// the relay server could not be reached: the helper may call again.
    NotConnected,
    /// Shown briefly, then the panel closes by itself.
    Ended,
}
