use cyrano_ai_support_session::Recording;
use cyrano_settings::MicrophoneTest;

/// The settings window's test of the microphone: a recording whose audio is
/// thrown away as it comes, and whose level the window shows.
pub(crate) struct RecordingMicrophoneTest {
    recording: Box<dyn Recording>,
}

impl RecordingMicrophoneTest {
    pub(crate) fn new(recording: Box<dyn Recording>) -> Self {
        RecordingMicrophoneTest { recording }
    }
}

impl MicrophoneTest for RecordingMicrophoneTest {
    fn level(&mut self) -> f32 {
        // The recording keeps what it needs for the level.
        let _thrown_away = self.recording.take_audio();
        self.recording.level()
    }
}
