use std::sync::atomic::{AtomicU32, Ordering};

use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

/// The start of the names of the tests' keys in the current user's registry,
/// which nothing else writes in.
const TESTS_KEY_PREFIX: &str = r"Software\CyranoTests";

/// Tells apart the keys of the tests that run at once in one process.
static NEXT_KEY_NUMBER: AtomicU32 = AtomicU32::new(0);

/// A key of the current user's registry of a test's own, which it deletes
/// with all that it holds when dropped, as a temporary directory is.
///
/// The keys share no parent of the tests' own: a test that deleted such a
/// parent once it held no other key could do so just as another test was
/// making its own key there, which Windows then refused, as the parent was
/// being deleted.
pub(crate) struct TemporaryRegistryKey {
    path: String,
}

impl TemporaryRegistryKey {
    pub(crate) fn new() -> TemporaryRegistryKey {
        let key_number = NEXT_KEY_NUMBER.fetch_add(1, Ordering::Relaxed);
        TemporaryRegistryKey { path: format!(r"{TESTS_KEY_PREFIX}-{}-{key_number}", std::process::id()) }
    }

    /// The path of `subkey` of this key, which writing a value makes.
    pub(crate) fn subkey_path(&self, subkey: &str) -> String {
        format!(r"{}\{subkey}", self.path)
    }
}

impl Drop for TemporaryRegistryKey {
    fn drop(&mut self) {
        // A key that no value made is not there to delete.
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&self.path);
    }
}
