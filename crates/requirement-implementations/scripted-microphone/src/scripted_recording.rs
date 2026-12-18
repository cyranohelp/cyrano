use std::collections::VecDeque;

use cyrano_ai_support_session::{RecordedAudio, Recording};

const SAMPLE_RATE: u32 = 16_000;

/// A recording of the scripted levels. Its audio is half a second of
/// silence, taken all at once: a scripted speech recognizer, or the fake
/// server in OpenAI's place, hears a fixed request in it. OpenAI transcribes
/// no less than a tenth of a second.
pub(crate) struct ScriptedRecording {
    levels: VecDeque<f32>,
    audio_taken: bool,
}

impl ScriptedRecording {
    pub(crate) fn new(levels: Vec<f32>) -> Self {
        ScriptedRecording { levels: levels.into(), audio_taken: false }
    }
}

impl Recording for ScriptedRecording {
    fn level(&mut self) -> f32 {
        self.levels.pop_front().unwrap_or(0.0)
    }

    fn take_audio(&mut self) -> RecordedAudio {
        let samples = if self.audio_taken { Vec::new() } else { vec![0.0; (SAMPLE_RATE / 2) as usize] };
        self.audio_taken = true;
        RecordedAudio { samples, sample_rate: SAMPLE_RATE }
    }

    fn finish(mut self: Box<Self>) -> RecordedAudio {
        self.take_audio()
    }
}
