use cyrano_configuration::KeyedAiProvider;

use crate::ProviderKeyVerdict;

/// Asks an AI provider whether it accepts a provider key, so that the window
/// can say whether the key works as soon as it is pasted. The entrypoint
/// implements it; the call may take seconds, so the window makes it off its
/// thread.
pub trait ProviderKeyCheck: Send + Sync {
    fn check(&self, keyed_ai_provider: KeyedAiProvider, provider_key: &str) -> ProviderKeyVerdict;
}
