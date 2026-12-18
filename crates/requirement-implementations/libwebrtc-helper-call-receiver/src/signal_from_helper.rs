/// What the helper's support app tells the desktop app's side of a remote support
/// session through the signaling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignalFromHelper {
    /// The support app that made the helper call joined the remote support
    /// session that answers it: it is ready for the offer.
    Ready,
    /// The answer to the offer: a complete SDP, with every ICE candidate
    /// gathered.
    Answer { sdp: String },
    /// The helper ended it.
    End,
}
