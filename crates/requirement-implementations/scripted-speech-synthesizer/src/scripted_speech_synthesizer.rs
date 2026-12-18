use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{Language, SpeechSynthesizer};

/// How long the demo's voice speaks each text.
const ECHOED_SPEAKING_TIME: Duration = Duration::from_secs(3);

/// Records what it is asked to say instead of saying it. It speaks each text
/// until it is stopped or told that it has finished.
#[derive(Clone, Default)]
pub struct ScriptedSpeechSynthesizer {
    record: Arc<Mutex<SpeechRecord>>,
    /// Also prints every text, so that the demo can be followed.
    echo: bool,
}

#[derive(Default)]
struct SpeechRecord {
    spoken_texts: Vec<String>,
    /// The language of each spoken text.
    spoken_languages: Vec<Language>,
    stops: usize,
    /// When the text being spoken started, while it is.
    speaking_since: Option<Instant>,
}

impl ScriptedSpeechSynthesizer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Prints every text to standard error, and speaks it for a few seconds
    /// of real time, as a voice would.
    pub fn echoing() -> Self {
        ScriptedSpeechSynthesizer { echo: true, ..Self::default() }
    }

    pub fn spoken_texts(&self) -> Vec<String> {
        self.lock_record().spoken_texts.clone()
    }

    /// The language it was given with each spoken text.
    pub fn spoken_languages(&self) -> Vec<Language> {
        self.lock_record().spoken_languages.clone()
    }

    pub fn stops(&self) -> usize {
        self.lock_record().stops
    }

    /// The text being spoken comes to its end.
    pub fn finish_speaking(&self) {
        self.lock_record().speaking_since = None;
    }

    fn lock_record(&self) -> std::sync::MutexGuard<'_, SpeechRecord> {
        self.record.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SpeechSynthesizer for ScriptedSpeechSynthesizer {
    fn speak(&self, text: &str, language: Language) {
        if self.echo {
            eprintln!("[voice] {text}");
        }
        let mut record = self.lock_record();
        record.spoken_texts.push(text.to_string());
        record.spoken_languages.push(language);
        record.speaking_since = Some(Instant::now());
    }

    fn stop(&self) {
        let mut record = self.lock_record();
        record.stops += 1;
        record.speaking_since = None;
    }

    fn is_speaking(&self) -> bool {
        let speaking_since = self.lock_record().speaking_since;
        speaking_since.is_some_and(|speaking_since| !self.echo || speaking_since.elapsed() < ECHOED_SPEAKING_TIME)
    }
}
