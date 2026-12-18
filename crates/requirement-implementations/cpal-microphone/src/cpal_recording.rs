use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use cyrano_ai_support_session::{RecordedAudio, Recording};

/// A recording in progress on the microphone's own thread.
pub(crate) struct CpalRecording {
    /// The samples recorded since the audio was last taken.
    samples: Arc<Mutex<Vec<f32>>>,
    sample_rate: u32,
    /// The most recent tenth of a second of the audio taken, which the level
    /// still measures.
    taken_tail: Vec<f32>,
    stop_sender: Sender<()>,
    recording_thread: Option<JoinHandle<()>>,
}

impl CpalRecording {
    pub(crate) fn new(
        samples: Arc<Mutex<Vec<f32>>>,
        sample_rate: u32,
        stop_sender: Sender<()>,
        recording_thread: JoinHandle<()>,
    ) -> Self {
        CpalRecording {
            samples,
            sample_rate,
            taken_tail: Vec::new(),
            stop_sender,
            recording_thread: Some(recording_thread),
        }
    }

    fn level_window(&self) -> usize {
        (self.sample_rate / 10) as usize
    }

    fn stop(&mut self) {
        // The thread may have ended already, if the stream failed.
        let _ = self.stop_sender.send(());
        if let Some(recording_thread) = self.recording_thread.take() {
            let _ = recording_thread.join();
        }
    }
}

impl Recording for CpalRecording {
    fn level(&mut self) -> f32 {
        let window = self.level_window();
        let samples = self.samples.lock().unwrap_or_else(PoisonError::into_inner);
        let from_taken = window.saturating_sub(samples.len()).min(self.taken_tail.len());
        let recent_samples = self.taken_tail[self.taken_tail.len() - from_taken..]
            .iter()
            .chain(&samples[samples.len().saturating_sub(window)..]);
        let (sum_of_squares, count) = recent_samples
            .fold((0.0, 0), |(sum_of_squares, count), sample| (sum_of_squares + sample * sample, count + 1));
        if count == 0 {
            return 0.0;
        }
        (sum_of_squares / count as f32).sqrt()
    }

    fn take_audio(&mut self) -> RecordedAudio {
        let taken_samples = std::mem::take(&mut *self.samples.lock().unwrap_or_else(PoisonError::into_inner));
        let window = self.level_window();
        self.taken_tail.extend_from_slice(&taken_samples[taken_samples.len().saturating_sub(window)..]);
        let excess = self.taken_tail.len().saturating_sub(window);
        self.taken_tail.drain(..excess);
        RecordedAudio { samples: taken_samples, sample_rate: self.sample_rate }
    }

    fn finish(mut self: Box<Self>) -> RecordedAudio {
        self.stop();
        self.take_audio()
    }
}

impl Drop for CpalRecording {
    fn drop(&mut self) {
        self.stop();
    }
}
