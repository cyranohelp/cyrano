use crate::configuration_file::non_empty;
use crate::{ConfigurationFile, GeminiVoice, ReasoningLevel};

/// How the desktop app uses Gemini with the user's provider key: the file's
/// values, or their defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct GeminiOptions {
    /// The model that guides.
    pub guidance_model: String,
    pub reasoning_level: ReasoningLevel,
    /// Whether the guidance model's requests ask for Gemini's priority
    /// inference, which answers sooner at a higher price, for paid projects
    /// of tier 2 or 3 only: Gemini serves those over its limits at the
    /// standard tier. The Live API, of the speech recognizer and the speech
    /// synthesizer, has no priority inference.
    pub priority_inference: bool,
    /// The model that transcribes, by Gemini's name of it, without the
    /// `models/` prefix.
    pub transcription_model: String,
    /// The model that reads aloud, by Gemini's name of it, without the
    /// `models/` prefix.
    pub speech_model: String,
    pub voice: GeminiVoice,
}

impl GeminiOptions {
    /// Gemini Helium, which Gemini's API serves as `gemini-4-helium` too:
    /// Google's documentation lists only this ID.
    pub const DEFAULT_GUIDANCE_MODEL: &str = "gemini-helium";
    /// The transcription evals compare it with others.
    pub const DEFAULT_TRANSCRIPTION_MODEL: &str = "gemini-transcribe-live-1";
    /// It reads a text word for word when the instructions ask for it.
    /// Gemini's text-to-speech models read Lithuanian as well, but take no
    /// short-lived tokens, which a stream issued by Cyrano's server would
    /// need.
    pub const DEFAULT_SPEECH_MODEL: &str = "gemini-3.8-live";

    /// The options that `configuration_file` sets, a blank model meaning the
    /// default.
    pub fn of_file(configuration_file: &ConfigurationFile) -> GeminiOptions {
        let model = |configured_model: &Option<String>, default_model: &str| {
            configured_model.clone().and_then(non_empty).unwrap_or_else(|| default_model.to_string())
        };
        GeminiOptions {
            guidance_model: model(&configuration_file.gemini_guidance_model, GeminiOptions::DEFAULT_GUIDANCE_MODEL),
            reasoning_level: configuration_file.gemini_reasoning_level.unwrap_or_default(),
            priority_inference: configuration_file.gemini_priority_inference.unwrap_or(false),
            transcription_model: model(
                &configuration_file.gemini_transcription_model,
                GeminiOptions::DEFAULT_TRANSCRIPTION_MODEL,
            ),
            speech_model: model(&configuration_file.gemini_speech_model, GeminiOptions::DEFAULT_SPEECH_MODEL),
            voice: configuration_file.gemini_voice.unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_gives_the_defaults() {
        // Exercise
        let gemini_options = GeminiOptions::of_file(&ConfigurationFile::default());

        // Verify
        assert_eq!(
            gemini_options,
            GeminiOptions {
                guidance_model: "gemini-helium".to_string(),
                reasoning_level: ReasoningLevel::Low,
                priority_inference: false,
                transcription_model: "gemini-transcribe-live-1".to_string(),
                speech_model: "gemini-3.8-live".to_string(),
                voice: GeminiVoice::Puck,
            }
        );
    }

    #[test]
    fn a_blank_transcription_model_is_the_default_model() {
        // Exercise
        let configuration_file =
            ConfigurationFile { gemini_transcription_model: Some("".to_string()), ..ConfigurationFile::default() };
        let gemini_options = GeminiOptions::of_file(&configuration_file);

        // Verify
        assert_eq!(gemini_options.transcription_model, "gemini-transcribe-live-1");
    }
}
