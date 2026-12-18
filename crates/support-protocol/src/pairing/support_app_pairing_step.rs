use crate::{SupportKey, UserName, UserPhoto};

/// What the support app does after a payload of the desktop app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SupportAppPairingStep {
    /// Send this payload, the support app's share, to the nameplate.
    Send(String),
    /// The support key arrived, with the name and the photo, if any, of the
    /// user who gives it: send `received_payload`, which tells the desktop
    /// app, then close the nameplate and ask the helper to save the key under
    /// that name.
    KeyReceived {
        support_key: SupportKey,
        user_name: UserName,
        user_photo: Option<UserPhoto>,
        received_payload: String,
    },
}
