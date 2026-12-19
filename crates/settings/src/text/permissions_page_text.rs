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
/// state, and what gets a missing one. Screen recording, and the request of
/// the microphone, are macOS's; switching the microphone on in the settings
/// of the system, Windows's too.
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
    /// On macOS, the button that opens System Settings.
    pub(crate) open_system_settings: &'static str,
    pub(crate) then_restart: &'static str,
    pub(crate) restart: &'static str,
    /// On Windows, the button that opens Settings, Windows's own app.
    pub(crate) open_windows_settings: &'static str,
    /// On Windows, the instruction before the place in Settings where the
    /// microphone is switched on for Windows's "desktop apps", the programs
    /// that are not packaged, Cyrano among them, which Windows lets use it
    /// only once it is on for apps too. It describes the switches rather
    /// than quote their names.
    pub(crate) switch_on_microphone_in: &'static str,
    /// Where Settings switch the microphone on, as Windows names its pages in
    /// the language.
    pub(crate) microphone_place: &'static str,
}

impl PermissionsPageText {
    /// The button that opens the system's settings of the microphone.
    pub(crate) fn open_microphone_settings(&self) -> &'static str {
        if cfg!(target_os = "windows") { self.open_windows_settings } else { self.open_system_settings }
    }

    /// Where the system's settings switch the microphone on, on a system
    /// whose settings do not list Cyrano there: Windows lists one of its
    /// "desktop apps", the programs that are not packaged, only once it has
    /// used the microphone, and lets all of them use it, or none.
    pub(crate) fn microphone_place(&self) -> Option<&'static str> {
        cfg!(target_os = "windows").then_some(self.microphone_place)
    }
}
