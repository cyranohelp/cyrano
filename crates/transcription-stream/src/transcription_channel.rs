use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};

use crate::AudioInput;
use crate::pcm16_resampler::Pcm16Resampler;
use crate::stream_input::StreamInput;
use crate::stream_transcription::PublishedTranscript;

/// The transcription stream thread's link to the AI support session: the recording
/// comes in, resampled into chunks, and the transcript goes out.
pub struct TranscriptionChannel {
    stream_inputs: Receiver<StreamInput>,
    pcm16_resampler: Pcm16Resampler,
    /// Resampled audio not yet taken as a chunk.
    unsent_bytes: Vec<u8>,
    /// 100 milliseconds of audio, which the AI providers advise per message.
    chunk_bytes: usize,
    audio_ended: bool,
    published_transcript: Arc<Mutex<PublishedTranscript>>,
}

impl TranscriptionChannel {
    pub(crate) fn new(
        sample_rate: u32,
        stream_inputs: Receiver<StreamInput>,
        published_transcript: Arc<Mutex<PublishedTranscript>>,
    ) -> TranscriptionChannel {
        TranscriptionChannel {
            stream_inputs,
            pcm16_resampler: Pcm16Resampler::new(sample_rate),
            unsent_bytes: Vec::new(),
            chunk_bytes: sample_rate as usize / 10 * 2,
            audio_ended: false,
            published_transcript,
        }
    }

    /// The next chunk of the recording, or why there is none.
    pub fn receive_audio(&mut self) -> AudioInput {
        while !self.audio_ended {
            match self.stream_inputs.try_recv() {
                Ok(StreamInput::Audio(recorded_audio)) => {
                    self.unsent_bytes.extend(self.pcm16_resampler.resample(&recorded_audio));
                }
                Ok(StreamInput::End) => self.audio_ended = true,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return AudioInput::Abandoned,
            }
        }
        if self.unsent_bytes.len() >= self.chunk_bytes || (self.audio_ended && !self.unsent_bytes.is_empty()) {
            let chunk_end = self.chunk_bytes.min(self.unsent_bytes.len());
            return AudioInput::Chunk(self.unsent_bytes.drain(..chunk_end).collect());
        }
        if self.audio_ended { AudioInput::Ended } else { AudioInput::Waiting }
    }

    /// Shows the AI support session everything heard so far.
    pub fn publish_transcript(&self, transcript: String) {
        self.published_transcript.lock().unwrap_or_else(PoisonError::into_inner).transcript = transcript;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use cyrano_ai_support_session::RecordedAudio;

    use super::*;

    #[test]
    fn the_recording_comes_in_chunks_of_100_milliseconds() {
        // Setup SUT
        let (stream_input_sender, stream_inputs) = mpsc::channel();
        let mut transcription_channel = TranscriptionChannel::new(16_000, stream_inputs, Arc::default());

        // Exercise
        stream_input_sender
            .send(StreamInput::Audio(RecordedAudio { samples: vec![0.0; 2_500], sample_rate: 16_000 }))
            .unwrap();
        let audio_input = transcription_channel.receive_audio();

        // Verify
        assert_eq!(audio_input, AudioInput::Chunk(vec![0; 3_200]));
    }

    #[test]
    fn less_than_a_chunk_waits_while_the_user_speaks() {
        // Setup SUT
        let (stream_input_sender, stream_inputs) = mpsc::channel();
        let mut transcription_channel = TranscriptionChannel::new(16_000, stream_inputs, Arc::default());

        // Exercise
        stream_input_sender
            .send(StreamInput::Audio(RecordedAudio { samples: vec![0.0; 800], sample_rate: 16_000 }))
            .unwrap();
        let audio_input = transcription_channel.receive_audio();

        // Verify
        assert_eq!(audio_input, AudioInput::Waiting);
    }

    #[test]
    fn the_last_chunk_may_be_shorter_once_the_user_has_finished() {
        // Setup SUT
        let (stream_input_sender, stream_inputs) = mpsc::channel();
        let mut transcription_channel = TranscriptionChannel::new(16_000, stream_inputs, Arc::default());

        // Exercise
        stream_input_sender
            .send(StreamInput::Audio(RecordedAudio { samples: vec![0.0; 800], sample_rate: 16_000 }))
            .unwrap();
        stream_input_sender.send(StreamInput::End).unwrap();
        let audio_input = transcription_channel.receive_audio();

        // Verify
        assert_eq!(audio_input, AudioInput::Chunk(vec![0; 1_600]));
    }

    #[test]
    fn the_audio_ends_after_its_last_chunk_even_once_the_ai_support_session_has_let_go() {
        // Setup SUT
        let (stream_input_sender, stream_inputs) = mpsc::channel();
        let mut transcription_channel = TranscriptionChannel::new(16_000, stream_inputs, Arc::default());
        stream_input_sender
            .send(StreamInput::Audio(RecordedAudio { samples: vec![0.0; 800], sample_rate: 16_000 }))
            .unwrap();
        stream_input_sender.send(StreamInput::End).unwrap();
        drop(stream_input_sender);
        transcription_channel.receive_audio();

        // Exercise
        let audio_input = transcription_channel.receive_audio();

        // Verify
        assert_eq!(audio_input, AudioInput::Ended);
    }

    #[test]
    fn a_transcription_dropped_without_finishing_is_abandoned() {
        // Setup SUT
        let (stream_input_sender, stream_inputs) = mpsc::channel::<StreamInput>();
        let mut transcription_channel = TranscriptionChannel::new(16_000, stream_inputs, Arc::default());

        // Exercise
        drop(stream_input_sender);
        let audio_input = transcription_channel.receive_audio();

        // Verify
        assert_eq!(audio_input, AudioInput::Abandoned);
    }
}
