use cyrano_ai_support_session::Microphone;
use cyrano_cpal_microphone::CpalMicrophone;
use cyrano_settings::{MicrophonePermission, MicrophoneTest, Permissions};
use windows::Security::Authorization::AppCapabilityAccess::{AppCapability, AppCapabilityAccessStatus};
use windows::core::HSTRING;

use crate::window_capabilities::recording_microphone_test::RecordingMicrophoneTest;

/// The page of Windows's Settings that switches the microphone on.
const MICROPHONE_SETTINGS_URI: &str = "ms-settings:privacy-microphone";

/// Windows's privacy settings for the microphone, which Windows itself reads
/// through its capability access: whether the user, or a policy of the
/// computer, lets the desktop app, one of Windows's "desktop apps", the
/// programs that are not packaged, use the microphone. Windows asks nothing:
/// the user switches it on in Settings, with every desktop app at once.
/// Windows asks no permission to record the screen.
pub(crate) struct WindowsPermissions;

impl Permissions for WindowsPermissions {
    /// Allowed whenever Windows does not say that it denies the microphone,
    /// or cannot say: a wrong refusal would keep the setup wizard from going
    /// on, and open the permissions at every start, while a wrong grant only
    /// leaves the level bars flat.
    fn microphone(&self) -> MicrophonePermission {
        let access_status =
            AppCapability::Create(&HSTRING::from("microphone")).and_then(|app_capability| app_capability.CheckAccess());
        match access_status {
            Ok(AppCapabilityAccessStatus::DeniedByUser | AppCapabilityAccessStatus::DeniedBySystem) => {
                MicrophonePermission::Denied
            }
            Ok(_) => MicrophonePermission::Granted,
            Err(error) => {
                eprintln!("cyrano: Windows's access to the microphone: {error}");
                MicrophonePermission::Granted
            }
        }
    }

    /// Windows shows no dialog: its Settings alone switch the microphone on.
    fn request_microphone(&self) -> MicrophonePermission {
        self.microphone()
    }

    fn start_microphone_test(&self) -> Result<Box<dyn MicrophoneTest>, String> {
        let recording = CpalMicrophone::new().start_recording().map_err(|error| error.to_string())?;
        Ok(Box::new(RecordingMicrophoneTest::new(recording)))
    }

    fn screen_recording(&self) -> Option<bool> {
        None
    }

    fn open_microphone_settings(&self) {
        if let Err(error) = crate::window_capabilities::shell_open::shell_open(MICROPHONE_SETTINGS_URI) {
            eprintln!("cyrano: opening Windows's Settings: {error}");
        }
    }

    /// Never called: Windows asks no permission to record the screen.
    fn request_screen_recording(&self) {}

    /// Never called: Windows asks no permission to record the screen.
    fn open_screen_recording_settings(&self) {}
}
