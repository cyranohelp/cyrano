use cyrano_configuration::KeyedAiProvider;

/// The provider keys of the AI providers of a run's models, from the
/// environment: `OPENAI_API_KEY` and `GEMINI_API_KEY`.
pub(crate) struct ProviderKeys {
    openai_provider_key: String,
    gemini_provider_key: String,
}

impl ProviderKeys {
    /// Reads the key of each provider among `models`. A provider that no
    /// model needs gets no key.
    pub(crate) fn of_environment(models: &[String]) -> Result<ProviderKeys, String> {
        let provider_key = |keyed_ai_provider: KeyedAiProvider, variable: &str| {
            if !models.iter().any(|model| model_provider(model) == keyed_ai_provider) {
                return Ok(String::new());
            }
            std::env::var(variable).map_err(|_| format!("{variable} is not set"))
        };
        Ok(ProviderKeys {
            openai_provider_key: provider_key(KeyedAiProvider::OpenAi, "OPENAI_API_KEY")?,
            gemini_provider_key: provider_key(KeyedAiProvider::Gemini, "GEMINI_API_KEY")?,
        })
    }

    pub(crate) fn provider_key(&self, keyed_ai_provider: KeyedAiProvider) -> &str {
        match keyed_ai_provider {
            KeyedAiProvider::OpenAi => &self.openai_provider_key,
            KeyedAiProvider::Gemini => &self.gemini_provider_key,
        }
    }
}

/// The AI provider of the transcription model `model`, by its name: Gemini's
/// start with `gemini-`, and every other is OpenAI's.
pub(crate) fn model_provider(model: &str) -> KeyedAiProvider {
    if model.starts_with("gemini-") { KeyedAiProvider::Gemini } else { KeyedAiProvider::OpenAi }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gemini_model_is_gemini_s() {
        // Exercise and verify
        assert_eq!(model_provider("gemini-transcribe-live-1"), KeyedAiProvider::Gemini);
    }

    #[test]
    fn any_other_model_is_openai_s() {
        // Exercise and verify
        assert_eq!(model_provider("gpt-live-transcribe"), KeyedAiProvider::OpenAi);
    }
}
