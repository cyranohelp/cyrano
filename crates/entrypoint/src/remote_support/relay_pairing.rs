use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::SystemTime;

use cyrano_configuration::{HelperId, HelpersFile, RelayUrl, StoredSupportKey};
use cyrano_settings::{Pairing, PairingProgress};
use cyrano_support_protocol::SupportKey;

use crate::remote_support::configured_user_profile::configured_user_profile;
use crate::remote_support::pair_support_key::pair_support_key;
use crate::remote_support::pairing_end::PairingEnd;

/// A pairing that gives a new support key to a helper through the relay
/// server, on a thread of its own, which the settings window follows.
/// Dropping it cancels the pairing, and nothing changes.
pub(crate) struct RelayPairing {
    progress: Arc<Mutex<PairingProgress>>,
    cancelled: Arc<AtomicBool>,
}

impl RelayPairing {
    /// Starts pairing with the helper of `helper_id` in `helpers_file`, to
    /// give them a new support key through the relay server at `relay_url`.
    /// Once the support app has received the key, it saves it in the keychain
    /// and notes when the helper received it.
    pub(crate) fn start(helper_id: HelperId, relay_url: RelayUrl, helpers_file: PathBuf) -> RelayPairing {
        let progress = Arc::new(Mutex::new(PairingProgress::Connecting));
        let cancelled = Arc::new(AtomicBool::new(false));
        let thread_progress = Arc::clone(&progress);
        let thread_cancelled = Arc::clone(&cancelled);
        thread::spawn(move || {
            let report = |pairing_progress: PairingProgress| {
                *thread_progress.lock().unwrap_or_else(PoisonError::into_inner) = pairing_progress;
            };
            let show_pairing_code = |pairing_code: String| report(PairingProgress::PairingCodeShown { pairing_code });
            let pairing_end = configured_user_profile(&helpers_file).and_then(|user_profile| {
                pair_support_key(relay_url.as_str(), &user_profile, &show_pairing_code, &thread_cancelled)
            });
            let pairing_progress = match pairing_end {
                Ok(PairingEnd::KeyReceived { support_key }) => match save(&helper_id, &support_key, &helpers_file) {
                    Ok(()) => PairingProgress::KeyReceived,
                    Err(error) => {
                        eprintln!("cyrano: the support key that the pairing gave cannot be saved: {error}");
                        PairingProgress::Failed
                    }
                },
                Ok(PairingEnd::WrongPairingCode) => PairingProgress::WrongPairingCode,
                Ok(PairingEnd::Expired) => PairingProgress::Expired,
                // Only dropping the pairing cancels it, and then nothing
                // follows its progress any more.
                Ok(PairingEnd::Cancelled) => return,
                Err(error) => {
                    eprintln!("cyrano: the pairing failed: {error}");
                    PairingProgress::Failed
                }
            };
            report(pairing_progress);
        });
        RelayPairing { progress, cancelled }
    }
}

impl Pairing for RelayPairing {
    fn progress(&self) -> PairingProgress {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for RelayPairing {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// Saves `support_key` as the support key of `helper_id`, replacing
/// the one they had, and notes that they received it now.
fn save(helper_id: &HelperId, support_key: &SupportKey, helpers_file: &Path) -> Result<(), String> {
    StoredSupportKey::save(helper_id, support_key.as_bytes())?;
    HelpersFile::record_key_received(helper_id, SystemTime::now(), helpers_file)
}
