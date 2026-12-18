/// What the desktop app does after a payload of the support app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DesktopAppPairingStep {
    /// Send this payload, the support key's box, to the nameplate.
    Send(String),
    /// The support app has received the support key: close the nameplate,
    /// and show that the key was received.
    KeyReceived,
}
