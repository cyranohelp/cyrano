use crate::configuration_file::non_empty;
use crate::{ConfigurationFile, OpenAiVoice, ReasoningLevel};

/// How the desktop app uses OpenAI with the user's provider key: the file's
/// values, or their defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenAiOptions {
    /// The model that guides.
    pub guidance_model: String,
    pub reasoning_level: ReasoningLevel,
    /// Whether the guidance model's requests ask for OpenAI's fast mode,
    /// which answers sooner at a higher price. The Realtime API, of the
    /// speech recognizer and the speech synthesizer, has no fast mode.
    pub fast_mode: bool,
    /// The model that transcribes, by OpenAI's name of it.
    pub transcription_model: String,
    /// The model that reads aloud, by OpenAI's name of it.
    pub speech_model: String,
    pub voice: OpenAiVoice,
}

impl OpenAiOptions {
    /// OpenAI's model of the best overall score in the benchmark, which
    /// weighs its correctness, its response time and its cost.
    pub const DEFAULT_GUIDANCE_MODEL: &str = "gpt-6.2-sol";
    /// It sends the words as it hears them, which OpenAI's other
    /// transcription models do only once the audio is committed. Cyrano's
    /// server configures the same. The transcription evals compare it with
    /// others.
    pub const DEFAULT_TRANSCRIPTION_MODEL: &str = "gpt-live-transcribe";
    /// OpenAI's replacement of its text-to-speech models, which reads a text
    /// word for word when the instructions ask for it. Cyrano's server
    /// configures the same.
    pub const DEFAULT_SPEECH_MODEL: &str = "gpt-realtime-2.1-mini";

    /// The options that `configuration_file` sets, a blank model meaning the
    /// default.
    pub fn of_file(configuration_file: &ConfigurationFile) -> OpenAiOptions {
        let model = |configured_model: &Option<String>, default_model: &str| {
            configured_model.clone().and_then(non_empty).unwrap_or_else(|| default_model.to_string())
        };
        OpenAiOptions {
            guidance_model: model(&configuration_file.openai_guidance_model, OpenAiOptions::DEFAULT_GUIDANCE_MODEL),
            reasoning_level: configuration_file.openai_reasoning_level.unwrap_or_default(),
            fast_mode: configuration_file.openai_fast_mode.unwrap_or(false),
            transcription_model: model(
                &configuration_file.openai_transcription_model,
                OpenAiOptions::DEFAULT_TRANSCRIPTION_MODEL,
            ),
            speech_model: model(&configuration_file.openai_speech_model, OpenAiOptions::DEFAULT_SPEECH_MODEL),
            voice: configuration_file.openai_voice.unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_gives_the_defaults() {
        // Exercise
        let openai_options = OpenAiOptions::of_file(&ConfigurationFile::default());

        // Verify
        assert_eq!(
            openai_options,
            OpenAiOptions {
                guidance_model: "gpt-6.2-sol".to_string(),
                reasoning_level: ReasoningLevel::Low,
                fast_mode: false,
                transcription_model: "gpt-live-transcribe".to_string(),
                speech_model: "gpt-realtime-2.1-mini".to_string(),
                voice: OpenAiVoice::Echo,
            }
        );
    }

    #[test]
    fn a_blank_guidance_model_is_the_default_model() {
        // Exercise
        let configuration_file =
            ConfigurationFile { openai_guidance_model: Some(" ".to_string()), ..ConfigurationFile::default() };
        let openai_options = OpenAiOptions::of_file(&configuration_file);

        // Verify
        assert_eq!(openai_options.guidance_model, "gpt-6.2-sol");
    }

    #[test]
    fn a_configured_speech_model_is_trimmed() {
        // Exercise
        let configuration_file = ConfigurationFile {
            openai_speech_model: Some(" gpt-realtime-3 ".to_string()),
            ..ConfigurationFile::default()
        };
        let openai_options = OpenAiOptions::of_file(&configuration_file);

        // Verify
        assert_eq!(openai_options.speech_model, "gpt-realtime-3");
    }
}
