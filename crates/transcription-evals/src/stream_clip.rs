use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{RecordedAudio, SpeechRecognizer};

use crate::clip::Clip;

/// How often a microphone hands over the audio that it has recorded, which
/// the AI support session sends on as `RecordedAudio`.
const RECORDED_AUDIO_INTERVAL: Duration = Duration::from_millis(100);
/// The silence before the user speaks, once the recording has started.
const LEADING_SILENCE: Duration = Duration::from_millis(300);
/// The silence after the user has spoken, until they say that they have
/// finished.
const TRAILING_SILENCE: Duration = Duration::from_millis(500);

/// What a speech recognizer made of a clip.
pub(crate) struct StreamedClip {
    /// The final transcript, empty when it heard nothing, or why the stream
    /// failed.
    pub(crate) transcript: Result<String, String>,
    /// From the end of the audio to the final transcript.
    pub(crate) latency: Duration,
    pub(crate) streamed_seconds: f64,
}

/// Streams `clip` through `speech_recognizer` as the AI support session
/// streams the microphone: framed by silences, in real time, then finished.
pub(crate) fn stream_clip(speech_recognizer: &dyn SpeechRecognizer, clip: &Clip) -> StreamedClip {
    let silence = |duration: Duration| vec![0.0; (duration.as_secs_f64() * f64::from(clip.sample_rate)) as usize];
    let samples: Vec<f32> =
        [silence(LEADING_SILENCE), clip.samples.clone(), silence(TRAILING_SILENCE)].into_iter().flatten().collect();
    let samples_per_recorded_audio = (RECORDED_AUDIO_INTERVAL.as_secs_f64() * f64::from(clip.sample_rate)) as usize;
    let mut transcription = speech_recognizer.start_transcription();
    let started_at = Instant::now();
    for (recorded_audio_index, recorded_samples) in samples.chunks(samples_per_recorded_audio).enumerate() {
        // Each recorded audio arrives once the microphone has recorded it,
        // timed from the start so that the delays do not add up.
        let recorded_at = started_at + RECORDED_AUDIO_INTERVAL * (recorded_audio_index as u32 + 1);
        thread::sleep(recorded_at.saturating_duration_since(Instant::now()));
        transcription.send_audio(RecordedAudio { samples: recorded_samples.to_vec(), sample_rate: clip.sample_rate });
    }
    let finished_at = Instant::now();
    let transcript = match transcription.finish().wait() {
        Some(Ok(request)) => Ok(request.map(|request| request.text().to_string()).unwrap_or_default()),
        Some(Err(requirement_error)) => Err(requirement_error.to_string()),
        None => Err("the transcription ended without a final transcript".to_string()),
    };
    StreamedClip {
        transcript,
        latency: finished_at.elapsed(),
        streamed_seconds: samples.len() as f64 / f64::from(clip.sample_rate),
    }
}
