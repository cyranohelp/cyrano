use cyrano_configuration::{KeyedAiProvider, ProviderKey};

/// One AI provider's key as the window edits it.
#[derive(Clone, PartialEq)]
pub(crate) struct ProviderKeyField {
    keyed_ai_provider: KeyedAiProvider,
    /// Blank when there is none, or `None` when the keychain could not be
    /// read. The window then neither shows nor saves it, so that saving
    /// never replaces a key it has not read.
    pub(crate) provider_key: Option<String>,
    /// The key in the keychain, which saving writes only when it changed.
    saved_provider_key: String,
}

impl ProviderKeyField {
    pub(crate) fn of_key(keyed_ai_provider: KeyedAiProvider, provider_key: Option<String>) -> ProviderKeyField {
        ProviderKeyField {
            keyed_ai_provider,
            saved_provider_key: provider_key.clone().unwrap_or_default(),
            provider_key,
        }
    }

    /// Writes the key to the keychain when it changed: a blank one removes
    /// it.
    pub(crate) fn save(&mut self) -> Result<(), String> {
        let Some(provider_key) = self.provider_key.as_deref().map(str::trim) else {
            return Ok(());
        };
        if provider_key == self.saved_provider_key {
            return Ok(());
        }
        if provider_key.is_empty() {
            ProviderKey::delete(self.keyed_ai_provider)
        } else {
            ProviderKey::save(self.keyed_ai_provider, provider_key)
        }?;
        self.saved_provider_key = provider_key.to_string();
        Ok(())
    }
}
