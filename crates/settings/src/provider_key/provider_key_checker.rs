use std::sync::Arc;
use std::time::{Duration, Instant};

use cyrano_configuration::KeyedAiProvider;
use eframe::egui::Context;

use crate::background_call::BackgroundCall;
use crate::{ProviderKeyCheck, ProviderKeyVerdict};

/// How long a key must stay unchanged before it is checked, so that typing
/// it does not ask the provider at every keystroke.
const QUIET_TIME: Duration = Duration::from_millis(600);

/// What the window says about the key in the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProviderKeyStatus {
    /// No key in the field.
    Blank,
    Checking,
    Checked(ProviderKeyVerdict),
}

/// A key with the provider it is for.
#[derive(Clone, Debug, PartialEq, Eq)]
struct KeyOfProvider {
    keyed_ai_provider: KeyedAiProvider,
    provider_key: String,
}

/// Checks the key in the field with its provider once it has stayed unchanged
/// for a moment, and remembers the verdict while the key stays the same.
pub(crate) struct ProviderKeyChecker {
    provider_key_check: Arc<dyn ProviderKeyCheck>,
    checked: Option<(KeyOfProvider, ProviderKeyVerdict)>,
    running: Option<(KeyOfProvider, BackgroundCall<ProviderKeyVerdict>)>,
    /// The key last seen in the field, and since when.
    seen: Option<(KeyOfProvider, Instant)>,
}

impl ProviderKeyChecker {
    pub(crate) fn new(provider_key_check: Arc<dyn ProviderKeyCheck>) -> ProviderKeyChecker {
        ProviderKeyChecker { provider_key_check, checked: None, running: None, seen: None }
    }

    /// The status of `provider_key` for `keyed_ai_provider`, checking it when
    /// it is new and has stayed unchanged long enough.
    pub(crate) fn status(
        &mut self,
        context: &Context,
        keyed_ai_provider: KeyedAiProvider,
        provider_key: &str,
    ) -> ProviderKeyStatus {
        let provider_key = provider_key.trim();
        if provider_key.is_empty() {
            // Clearing the field forgets the last verdict, so that pasting
            // the key again checks it again, as after the network returns.
            self.checked = None;
            self.seen = None;
            return ProviderKeyStatus::Blank;
        }
        let key_of_provider = KeyOfProvider { keyed_ai_provider, provider_key: provider_key.to_string() };
        if let Some((running_key, background_call)) = &self.running
            && let Some(verdict) = background_call.result()
        {
            // A call that ended without a verdict, as when it panicked,
            // could not tell.
            self.checked = Some((running_key.clone(), verdict.unwrap_or(ProviderKeyVerdict::Unknown)));
            self.running = None;
        }
        if let Some((checked_key, verdict)) = &self.checked
            && *checked_key == key_of_provider
        {
            return ProviderKeyStatus::Checked(*verdict);
        }
        if self.running.as_ref().is_some_and(|(running_key, _)| *running_key == key_of_provider) {
            return ProviderKeyStatus::Checking;
        }
        let now = Instant::now();
        let seen_since = match &self.seen {
            Some((seen_key, since)) if *seen_key == key_of_provider => *since,
            Some(_) | None => {
                self.seen = Some((key_of_provider.clone(), now));
                now
            }
        };
        let quiet_for = now.duration_since(seen_since);
        if quiet_for < QUIET_TIME {
            context.request_repaint_after(QUIET_TIME - quiet_for);
            return ProviderKeyStatus::Checking;
        }
        let provider_key_check = Arc::clone(&self.provider_key_check);
        let checked_key = key_of_provider.clone();
        let background_call = BackgroundCall::start(context, move || {
            provider_key_check.check(checked_key.keyed_ai_provider, &checked_key.provider_key)
        });
        // A call for a key since changed is left to end unheard.
        self.running = Some((key_of_provider, background_call));
        ProviderKeyStatus::Checking
    }
}
