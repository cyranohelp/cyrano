use std::thread;
use std::time::Duration;

use cyrano_ai_support_session::SpeechSynthesizer;
use cyrano_gemini_speech_synthesizer::GeminiSpeechSynthesizer;
use cyrano_openai_speech_synthesizer::{OpenAiSpeechSynthesizer, SpeechEndpoint};
use cyrano_settings::{SampledVoice, VoiceSample, VoiceSampleReader};

use crate::languages::ai_support_session_language;

/// How often the reader checks whether the sentence is still being read: the
/// window's button waits at most this long after the voice ends.
const SPEAKING_CHECK_INTERVAL: Duration = Duration::from_millis(50);

/// Reads a voice sample aloud with the speech synthesizer that the desktop
/// app would read with, made for the voice sample's AI provider, key, speech
/// model and voice.
pub(crate) struct SpeechSynthesizerVoiceSampleReader;

impl VoiceSampleReader for SpeechSynthesizerVoiceSampleReader {
    fn read_aloud(&self, voice_sample: VoiceSample) {
        let VoiceSample { provider_key, sampled_voice, sentence, language } = voice_sample;
        let speech_synthesizer: Box<dyn SpeechSynthesizer> = match sampled_voice {
            SampledVoice::OpenAi { speech_model, voice } => {
                Box::new(OpenAiSpeechSynthesizer::new(SpeechEndpoint::OpenAi {
                    provider_key,
                    speech_model,
                    voice: voice.name().to_string(),
                }))
            }
            SampledVoice::Gemini { speech_model, voice } => {
                Box::new(GeminiSpeechSynthesizer::new(provider_key, speech_model, voice.name().to_string()))
            }
        };
        speech_synthesizer.speak(sentence, ai_support_session_language(language));
        while speech_synthesizer.is_speaking() {
            thread::sleep(SPEAKING_CHECK_INTERVAL);
        }
    }
}
