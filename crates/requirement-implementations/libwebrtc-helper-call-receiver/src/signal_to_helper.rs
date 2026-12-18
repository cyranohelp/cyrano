/// What the desktop app's side of a remote support session tells the helper's
/// support app through the signaling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignalToHelper {
    /// The offer: a complete SDP, with every ICE candidate gathered.
    Offer { sdp: String },
    /// The user ended it, or the remote support session could not go on.
    End,
}
