use std::sync::Arc;

use eframe::egui::Context;

use crate::background_call::BackgroundCall;
use crate::{VoiceSample, VoiceSampleReader};

/// The voice sample being read aloud, if any: one at a time.
pub(crate) struct VoiceSampleState {
    voice_sample_reader: Arc<dyn VoiceSampleReader>,
    reading: Option<BackgroundCall<()>>,
}

impl VoiceSampleState {
    pub(crate) fn new(voice_sample_reader: Arc<dyn VoiceSampleReader>) -> VoiceSampleState {
        VoiceSampleState { voice_sample_reader, reading: None }
    }

    /// Whether a voice sample is being read aloud.
    pub(crate) fn is_reading(&mut self) -> bool {
        if self.reading.as_ref().is_some_and(|background_call| background_call.result().is_some()) {
            self.reading = None;
        }
        self.reading.is_some()
    }

    /// Reads `voice_sample` aloud, off the window's thread, which repaints
    /// when it ends.
    pub(crate) fn read_aloud(&mut self, context: &Context, voice_sample: VoiceSample) {
        let voice_sample_reader = Arc::clone(&self.voice_sample_reader);
        self.reading = Some(BackgroundCall::start(context, move || voice_sample_reader.read_aloud(voice_sample)));
    }
}
