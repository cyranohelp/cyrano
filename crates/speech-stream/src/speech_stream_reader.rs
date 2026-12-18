use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use cyrano_ai_support_session::Language;

use crate::PcmPlayer;
use crate::spoken_text::SpokenText;

/// Reads one text aloud on a speech stream of its own, playing the audio as
/// it arrives, until it has all been played or the flag is set: the samples
/// of the whole answer, if all of it arrived.
type RunSpeechStream = dyn Fn(&str, Language, &Arc<AtomicBool>) -> Result<Option<Vec<f32>>, String> + Send + Sync;

/// Reads each text aloud on a speech stream of the AI provider, on a thread
/// of its own. The AI support session repeats a step's text, on its own and when the
/// user asks: the last text read aloud whole is replayed, not bought again.
pub struct SpeechStreamReader {
    /// The rate of the speech streams' audio.
    sample_rate: u32,
    run_speech_stream: Arc<RunSpeechStream>,
    /// What is being spoken, if anything.
    speaking: Mutex<Option<Utterance>>,
    last_spoken_text: Arc<Mutex<Option<SpokenText>>>,
}

/// One text being spoken, on its own thread.
struct Utterance {
    /// Set to stop it.
    stopped: Arc<AtomicBool>,
    /// Set by its thread once it has all been played, or has failed.
    finished: Arc<AtomicBool>,
}

impl SpeechStreamReader {
    pub fn new(
        sample_rate: u32,
        run_speech_stream: impl Fn(&str, Language, &Arc<AtomicBool>) -> Result<Option<Vec<f32>>, String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        SpeechStreamReader {
            sample_rate,
            run_speech_stream: Arc::new(run_speech_stream),
            speaking: Mutex::new(None),
            last_spoken_text: Arc::new(Mutex::new(None)),
        }
    }

    /// Stops what is being spoken, and reads `text` aloud.
    pub fn speak(&self, text: &str, language: Language) {
        self.stop();
        let stopped = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        *self.speaking.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(Utterance { stopped: Arc::clone(&stopped), finished: Arc::clone(&finished) });
        let sample_rate = self.sample_rate;
        let run_speech_stream = Arc::clone(&self.run_speech_stream);
        let last_spoken_text = Arc::clone(&self.last_spoken_text);
        let text = text.to_string();
        thread::spawn(move || {
            let spoken = speak_or_replay(sample_rate, &*run_speech_stream, &last_spoken_text, text, language, &stopped);
            if let Err(error) = spoken {
                eprintln!("cyrano: the voice cannot speak: {error}");
            }
            finished.store(true, Ordering::Relaxed);
        });
    }

    pub fn stop(&self) {
        if let Some(utterance) = self.speaking.lock().unwrap_or_else(PoisonError::into_inner).take() {
            utterance.stopped.store(true, Ordering::Relaxed);
        }
    }

    pub fn is_speaking(&self) -> bool {
        self.speaking
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|utterance| !utterance.finished.load(Ordering::Relaxed))
    }
}

/// Replays `text` if it was the last one read aloud whole, else reads it on a
/// speech stream and keeps its audio.
fn speak_or_replay(
    sample_rate: u32,
    run_speech_stream: &RunSpeechStream,
    last_spoken_text: &Mutex<Option<SpokenText>>,
    text: String,
    language: Language,
    stopped: &Arc<AtomicBool>,
) -> Result<(), String> {
    let replayed_samples = last_spoken_text
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .filter(|spoken_text| spoken_text.text == text && spoken_text.language == language)
        .map(|spoken_text| Arc::clone(&spoken_text.samples));
    if let Some(replayed_samples) = replayed_samples {
        let pcm_player = PcmPlayer::open(sample_rate, Arc::clone(stopped))?;
        pcm_player.append(&replayed_samples);
        pcm_player.play_to_end();
        return Ok(());
    }
    if let Some(samples) = run_speech_stream(&text, language, stopped)? {
        *last_spoken_text.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(SpokenText { text, language, samples: Arc::new(samples) });
    }
    Ok(())
}
