/// What the user hears of the helper during a remote support session.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HelperVoice {
    /// Whether the helper's microphone is on, as their support app says.
    pub microphone_on: bool,
    /// How loud the helper's voice is now, from 0 for silence to 1.
    pub level: f32,
}
