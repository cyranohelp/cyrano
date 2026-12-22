use crate::KeyedAiProvider;
use crate::keychain_entry::KeychainEntry;

/// The user's own key for an AI provider, kept in the system's keychain
/// (macOS's Keychain, the Secret Service on Linux, Windows's Credential
/// Manager), never in the
/// configuration file. Each provider's key is kept apart, so that switching
/// provider keeps the other's.
pub struct ProviderKey;

impl ProviderKey {
    /// The key, or none when the user has not entered one.
    pub fn load(keyed_ai_provider: KeyedAiProvider) -> Result<Option<String>, String> {
        provider_keychain_entry(keyed_ai_provider)?.get_password()
    }

    pub fn save(keyed_ai_provider: KeyedAiProvider, provider_key: &str) -> Result<(), String> {
        provider_keychain_entry(keyed_ai_provider)?.set_password(provider_key)
    }

    /// Removes the key. A key that is not there is already removed.
    pub fn delete(keyed_ai_provider: KeyedAiProvider) -> Result<(), String> {
        provider_keychain_entry(keyed_ai_provider)?.delete_credential()
    }
}

fn provider_keychain_entry(keyed_ai_provider: KeyedAiProvider) -> Result<KeychainEntry, String> {
    KeychainEntry::open(match keyed_ai_provider {
        KeyedAiProvider::OpenAi => "openai",
        KeyedAiProvider::Gemini => "gemini",
    })
}
