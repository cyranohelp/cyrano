use std::time::Duration;

use cyrano_configuration::KeyedAiProvider;
use cyrano_settings::{ProviderKeyCheck, ProviderKeyVerdict};
use ureq::Agent;

/// Long enough for a slow connection, short enough that the settings window
/// says soon that it cannot tell.
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);

/// Checks a provider key by listing the provider's models with it: the
/// cheapest request that needs a valid key, and one that uses none of the
/// user's quota.
pub(crate) struct UreqProviderKeyCheck {
    agent: Agent,
}

impl UreqProviderKeyCheck {
    pub(crate) fn new() -> Self {
        let agent =
            Agent::config_builder().http_status_as_error(false).timeout_global(Some(CHECK_TIMEOUT)).build().into();
        UreqProviderKeyCheck { agent }
    }
}

impl ProviderKeyCheck for UreqProviderKeyCheck {
    fn check(&self, keyed_ai_provider: KeyedAiProvider, provider_key: &str) -> ProviderKeyVerdict {
        // A key with other characters, as with the quotes of a message it
        // was copied from, cannot even be sent: no provider makes one.
        if !is_printable_ascii(provider_key.trim()) {
            return ProviderKeyVerdict::Refused;
        }
        let request = match keyed_ai_provider {
            KeyedAiProvider::OpenAi => self
                .agent
                .get("https://api.openai.com/v1/models")
                .header("Authorization", format!("Bearer {}", provider_key.trim())),
            KeyedAiProvider::Gemini => self
                .agent
                .get("https://generativelanguage.googleapis.com/v1beta/models")
                .header("x-goog-api-key", provider_key.trim()),
        };
        match request.call() {
            Ok(response) => verdict_of_status(keyed_ai_provider, response.status().as_u16()),
            Err(error) => {
                eprintln!("cyrano: checking the provider key: {error}");
                ProviderKeyVerdict::Unknown
            }
        }
    }
}

/// Whether `provider_key` has only the printable ASCII characters that keys
/// are made of, without spaces.
fn is_printable_ascii(provider_key: &str) -> bool {
    provider_key.bytes().all(|byte| byte.is_ascii_graphic())
}

/// What the status of the list of models says of the key: refused when the
/// provider rejects its credentials, as Gemini answers 400 to a malformed
/// key; unknown when the provider fails or limits the rate, and when OpenAI
/// answers 403, as it does to a restricted key that may not list models but
/// may guide.
fn verdict_of_status(keyed_ai_provider: KeyedAiProvider, status: u16) -> ProviderKeyVerdict {
    match (keyed_ai_provider, status) {
        (KeyedAiProvider::OpenAi | KeyedAiProvider::Gemini, 200) => ProviderKeyVerdict::Accepted,
        (KeyedAiProvider::OpenAi, 401) | (KeyedAiProvider::Gemini, 400 | 401 | 403) => ProviderKeyVerdict::Refused,
        (KeyedAiProvider::OpenAi | KeyedAiProvider::Gemini, _) => ProviderKeyVerdict::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listed_model_list_accepts_the_key() {
        // Exercise
        let verdict = verdict_of_status(KeyedAiProvider::OpenAi, 200);

        // Verify
        assert_eq!(verdict, ProviderKeyVerdict::Accepted);
    }

    #[test]
    fn rejected_credentials_refuse_the_key() {
        for (keyed_ai_provider, status) in [
            (KeyedAiProvider::OpenAi, 401),
            (KeyedAiProvider::Gemini, 400),
            (KeyedAiProvider::Gemini, 401),
            (KeyedAiProvider::Gemini, 403),
        ] {
            // Exercise
            let verdict = verdict_of_status(keyed_ai_provider, status);

            // Verify
            assert_eq!(verdict, ProviderKeyVerdict::Refused, "{keyed_ai_provider:?} {status}");
        }
    }

    #[test]
    fn a_restricted_openai_key_is_left_unknown() {
        // Exercise
        let verdict = verdict_of_status(KeyedAiProvider::OpenAi, 403);

        // Verify
        assert_eq!(verdict, ProviderKeyVerdict::Unknown);
    }

    #[test]
    fn a_failing_or_busy_provider_leaves_the_key_unknown() {
        for status in [429, 500, 503] {
            // Exercise
            let verdict = verdict_of_status(KeyedAiProvider::Gemini, status);

            // Verify
            assert_eq!(verdict, ProviderKeyVerdict::Unknown, "status {status}");
        }
    }

    #[test]
    fn a_key_wrapped_in_curly_quotes_is_not_printable_ascii() {
        // Exercise
        let printable = is_printable_ascii("“sk-abc123”");

        // Verify
        assert!(!printable);
    }

    #[test]
    fn a_plain_key_is_printable_ascii() {
        // Exercise
        let printable = is_printable_ascii("sk-proj-abc_123");

        // Verify
        assert!(printable);
    }
}
