mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

pub(crate) use english::ENGLISH;
pub(crate) use french::FRENCH;
pub(crate) use german::GERMAN;
pub(crate) use italian::ITALIAN;
pub(crate) use lithuanian::LITHUANIAN;
pub(crate) use polish::POLISH;
pub(crate) use portuguese::PORTUGUESE;
pub(crate) use spanish::SPANISH;
/// The permissions page: the microphone and screen recording, each with its
/// state, and what gets a missing one.
pub(crate) struct PermissionsPageText {
    pub(crate) title: &'static str,
    pub(crate) microphone: &'static str,
    pub(crate) microphone_granted: &'static str,
    pub(crate) microphone_denied: &'static str,
    pub(crate) microphone_not_asked: &'static str,
    pub(crate) allow_microphone: &'static str,
    pub(crate) microphone_test_failed: &'static str,
    pub(crate) screen_recording: &'static str,
    pub(crate) screen_recording_granted: &'static str,
    pub(crate) screen_recording_denied: &'static str,
    /// The first instruction, before the place in the system's settings.
    pub(crate) switch_on_in: &'static str,
    /// Where the system's settings grant screen recording. macOS has no
    /// Lithuanian, so its Lithuanian users see its English names.
    pub(crate) screen_recording_place: &'static str,
    pub(crate) open_system_settings: &'static str,
    pub(crate) then_restart: &'static str,
    pub(crate) restart: &'static str,
}
