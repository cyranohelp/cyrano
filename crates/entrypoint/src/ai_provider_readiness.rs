use cyrano_cloud_client::{CloudClient, CloudError, Plan};
use cyrano_configuration::{AiProvider, KeyedAiProvider, ProviderKey};

/// Whether the AI provider lets the desktop app guide, as far as the desktop app can
/// tell at start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AiProviderReadiness {
    Ready,
    /// With Cyrano as the AI provider: no account is signed in, it has no plan, its
    /// family has used this month's allowance, or the server no longer serves
    /// this version of the desktop app. With a provider key: none is in the
    /// keychain. The settings window's AI provider page says which, and only
    /// it can fix most of them.
    NeedsSettings,
}

/// The readiness of `ai_provider`: of the account of `cloud_client` for
/// Cyrano, else of the provider key.
pub(crate) fn ai_provider_readiness(ai_provider: AiProvider, cloud_client: &CloudClient) -> AiProviderReadiness {
    match ai_provider {
        AiProvider::Cyrano => cyrano_account_readiness(cloud_client),
        AiProvider::OpenAi => provider_key_readiness(KeyedAiProvider::OpenAi),
        AiProvider::Gemini => provider_key_readiness(KeyedAiProvider::Gemini),
    }
}

fn provider_key_readiness(keyed_ai_provider: KeyedAiProvider) -> AiProviderReadiness {
    match ProviderKey::load(keyed_ai_provider) {
        Ok(Some(_provider_key)) => AiProviderReadiness::Ready,
        Ok(None) => AiProviderReadiness::NeedsSettings,
        // The keychain could not tell: the desktop app starts, and each
        // AI support session says what it cannot do.
        Err(error) => {
            eprintln!("cyrano: the provider key cannot be checked: {error}");
            AiProviderReadiness::Ready
        }
    }
}

fn cyrano_account_readiness(cloud_client: &CloudClient) -> AiProviderReadiness {
    match cloud_client.signed_in_email() {
        Ok(Some(_email)) => {}
        Ok(None) => return AiProviderReadiness::NeedsSettings,
        Err(cloud_error) => eprintln!("cyrano: the account: {cloud_error}"),
    }
    match cloud_client.account() {
        Ok(account) => match account.plan {
            Plan::None => AiProviderReadiness::NeedsSettings,
            // The server's own rule: a request is refused once the usage
            // reaches the allowance.
            Plan::Beta if account.usage_micro_usd >= account.allowance_micro_usd => AiProviderReadiness::NeedsSettings,
            Plan::Beta => AiProviderReadiness::Ready,
        },
        Err(
            CloudError::SignedOut
            | CloudError::NoPlan
            | CloudError::AllowanceExhausted
            | CloudError::DesktopAppOutdated,
        ) => AiProviderReadiness::NeedsSettings,
        // The server could not tell, as without a network: the desktop app
        // starts, and each AI support session says what it cannot do.
        Err(cloud_error @ (CloudError::NotFound | CloudError::ConversationExpired | CloudError::Other(_))) => {
            eprintln!("cyrano: the account cannot be checked: {cloud_error}");
            AiProviderReadiness::Ready
        }
    }
}
