use secret_service::blocking::SecretService;
use secret_service::{EncryptionType, Error};

use crate::Language;
use crate::default_keychain_collection_label::default_keychain_collection_label;

/// The Secret Service's collection of the `default` alias, where the
/// keychain's store writes every secret, and which the store never creates.
/// gnome-keyring has none until a password login unlocks its login keyring or
/// an application creates one: after an automatic login with no keyring yet,
/// every write failed. Like libsecret, the desktop app then creates it, named
/// in the system's language, and gnome-keyring asks the user for the new
/// keyring's password.
pub(crate) struct DefaultKeychainCollection;

impl DefaultKeychainCollection {
    /// Creates the collection unless the Secret Service has one, which may
    /// keep the calling thread until the user answers the Secret Service's
    /// prompt.
    pub(crate) fn create_if_missing() -> Result<(), String> {
        // Plain: nothing secret passes, only the collection's alias and name.
        let secret_service = SecretService::connect(EncryptionType::Plain).map_err(Self::problem)?;
        match secret_service.get_default_collection() {
            Ok(_) => Ok(()),
            Err(Error::NoResult) => {
                let language = Language::of_locale(sys_locale::get_locale().as_deref());
                secret_service
                    .create_collection(default_keychain_collection_label(language), "default")
                    .map(|_| ())
                    .map_err(Self::problem)
            }
            Err(problem) => Err(Self::problem(problem)),
        }
    }

    fn problem(error: Error) -> String {
        format!("the keychain's default collection cannot be created: {error}")
    }
}
