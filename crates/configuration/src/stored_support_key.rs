use crate::HelperId;
use crate::keychain_entry::KeychainEntry;

/// A support key is this many random bytes.
const SUPPORT_KEY_LENGTH: usize = 32;

/// The support key of one helper, kept in the system's keychain
/// (macOS's Keychain, the Secret Service on Linux, Windows's Credential
/// Manager) under the account
/// `support-key-<id>`, like the provider keys, never in a file. See
/// `docs/support-protocol.md`.
pub struct StoredSupportKey;

impl StoredSupportKey {
    /// The support key of the helper of `helper_id`, or none
    /// before they received one.
    pub fn load(helper_id: &HelperId) -> Result<Option<[u8; SUPPORT_KEY_LENGTH]>, String> {
        let Some(secret) = support_key_entry(helper_id)?.get_secret()? else {
            return Ok(None);
        };
        // The keychain may hold anything under the account, as written by
        // another program or by hand.
        <[u8; SUPPORT_KEY_LENGTH]>::try_from(secret.as_slice())
            .map(Some)
            .map_err(|_| format!("the support key in the keychain is not {SUPPORT_KEY_LENGTH} bytes long"))
    }

    /// Saves `support_key` in place of the helper's previous one.
    pub fn save(helper_id: &HelperId, support_key: &[u8; SUPPORT_KEY_LENGTH]) -> Result<(), String> {
        support_key_entry(helper_id)?.set_secret(support_key)
    }

    /// Removes the support key. A key that is not there is already removed.
    pub fn delete(helper_id: &HelperId) -> Result<(), String> {
        support_key_entry(helper_id)?.delete_credential()
    }
}

fn support_key_entry(helper_id: &HelperId) -> Result<KeychainEntry, String> {
    KeychainEntry::open(&format!("support-key-{helper_id}"))
}
