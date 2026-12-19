use std::process::Command;
use std::sync::mpsc;

use block2::RcBlock;
use cyrano_ai_support_session::Microphone;
use cyrano_cpal_microphone::CpalMicrophone;
use cyrano_settings::{MicrophonePermission, MicrophoneTest, Permissions};
use objc2::runtime::Bool;
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaType, AVMediaTypeAudio};
use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};

use crate::window_capabilities::recording_microphone_test::RecordingMicrophoneTest;

/// macOS's privacy permissions for the microphone and screen recording.
pub(crate) struct MacosPermissions {
    /// The desktop app that opened the window may not record the screen, even
    /// when the window's newer process may: the desktop app then needs the restart.
    pub(crate) screen_recording_denied_to_desktop_app: bool,
}

impl Permissions for MacosPermissions {
    fn microphone(&self) -> MicrophonePermission {
        // SAFETY: the audio media type is one of the two the method takes.
        let authorization_status = unsafe { AVCaptureDevice::authorizationStatusForMediaType(audio_media_type()) };
        match authorization_status {
            AVAuthorizationStatus::Authorized => MicrophonePermission::Granted,
            AVAuthorizationStatus::NotDetermined => MicrophonePermission::NotAsked,
            // Restricted, by a profile the user cannot change, counts as
            // denied: the system's settings are all the user can try.
            _ => MicrophonePermission::Denied,
        }
    }

    fn request_microphone(&self) -> MicrophonePermission {
        let (answer_sender, answer_receiver) = mpsc::channel();
        let handler = RcBlock::new(move |_granted: Bool| {
            // The caller may have stopped waiting.
            let _ = answer_sender.send(());
        });
        // SAFETY: the audio media type is one of the two the method takes,
        // and the block owns everything it uses.
        unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(audio_media_type(), &handler) };
        // The system answers once the user has.
        let _ = answer_receiver.recv();
        self.microphone()
    }

    fn start_microphone_test(&self) -> Result<Box<dyn MicrophoneTest>, String> {
        let recording = CpalMicrophone::new().start_recording().map_err(|error| error.to_string())?;
        Ok(Box::new(RecordingMicrophoneTest::new(recording)))
    }

    fn screen_recording(&self) -> Option<bool> {
        Some(!self.screen_recording_denied_to_desktop_app && CGPreflightScreenCaptureAccess())
    }

    fn open_microphone_settings(&self) {
        open_privacy_settings("Privacy_Microphone");
    }

    fn request_screen_recording(&self) {
        CGRequestScreenCaptureAccess();
    }

    fn open_screen_recording_settings(&self) {
        open_privacy_settings("Privacy_ScreenCapture");
    }
}

fn audio_media_type() -> &'static AVMediaType {
    // SAFETY: AVFoundation defines the constant for the process's lifetime.
    unsafe { AVMediaTypeAudio }.expect("AVFoundation defines the audio media type")
}

/// Opens the pane of System Settings' Privacy & Security that grants
/// `privacy_anchor`.
fn open_privacy_settings(privacy_anchor: &str) {
    let url = format!("x-apple.systempreferences:com.apple.preference.security?{privacy_anchor}");
    if let Err(error) = Command::new("open").arg(url).status() {
        eprintln!("cyrano: opening System Settings: {error}");
    }
}
