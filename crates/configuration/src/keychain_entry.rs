use std::fmt::Display;
#[cfg(feature = "development-secrets")]
use std::io::ErrorKind;
#[cfg(feature = "development-secrets")]
use std::path::PathBuf;

#[cfg(target_os = "linux")]
use crate::default_keychain_collection::DefaultKeychainCollection;

/// The keychain's service under which the desktop app keeps its secrets.
const KEYCHAIN_SERVICE: &str = "cyrano";

/// For development only, in a build with the feature `development-secrets`: a
/// directory whose files replace the keychain, one per keychain account, in
/// plain text. A build of the desktop app that is not signed changes its
/// signature with every build, so macOS asks for the keychain's password at
/// each start; this spares the developer that. The desktop app and its
/// settings window, which runs in a process of its own, both read the files at
/// each use, so they always agree. Without the feature, as in every release,
/// the variable is ignored, so that no environment can move the secrets out of
/// the keychain.
#[cfg(feature = "development-secrets")]
const DEVELOPMENT_SECRETS_DIRECTORY_VARIABLE: &str = "CYRANO_DEVELOPMENT_SECRETS_DIRECTORY";

/// The entry in which the desktop app keeps the secret of one keychain account:
/// in the system's keychain (macOS's Keychain, the Secret Service on Linux,
/// Windows's Credential Manager), or
/// in the file of the development secrets directory when the environment
/// variable names one in a build with the feature `development-secrets`.
pub(crate) enum KeychainEntry {
    System(keyring::Entry),
    #[cfg(feature = "development-secrets")]
    DevelopmentFile(PathBuf),
}

impl KeychainEntry {
    pub(crate) fn open(keychain_account: &str) -> Result<KeychainEntry, String> {
        #[cfg(feature = "development-secrets")]
        if let Some(directory) =
            std::env::var_os(DEVELOPMENT_SECRETS_DIRECTORY_VARIABLE).filter(|directory| !directory.is_empty())
        {
            return Ok(KeychainEntry::DevelopmentFile(PathBuf::from(directory).join(keychain_account)));
        }
        keyring::Entry::new(KEYCHAIN_SERVICE, keychain_account)
            .map(KeychainEntry::System)
            .map_err(|error| format!("the keychain cannot be opened: {error}"))
    }

    /// The password, or `None` when the entry holds none.
    pub(crate) fn get_password(&self) -> Result<Option<String>, String> {
        match self {
            KeychainEntry::System(entry) => missing_as_none(entry.get_password()),
            #[cfg(feature = "development-secrets")]
            KeychainEntry::DevelopmentFile(_) => {
                self.get_secret()?.map(|secret| String::from_utf8(secret).map_err(read_error)).transpose()
            }
        }
    }

    /// The secret, or `None` when the entry holds none.
    pub(crate) fn get_secret(&self) -> Result<Option<Vec<u8>>, String> {
        match self {
            KeychainEntry::System(entry) => missing_as_none(entry.get_secret()),
            #[cfg(feature = "development-secrets")]
            KeychainEntry::DevelopmentFile(path) => match std::fs::read(path) {
                Ok(secret) => Ok(Some(secret)),
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
                Err(error) => Err(read_error(error)),
            },
        }
    }

    pub(crate) fn set_password(&self, password: &str) -> Result<(), String> {
        match self {
            KeychainEntry::System(entry) => {
                #[cfg(target_os = "linux")]
                DefaultKeychainCollection::create_if_missing()?;
                entry.set_password(password).map_err(write_error)
            }
            #[cfg(feature = "development-secrets")]
            KeychainEntry::DevelopmentFile(_) => self.set_secret(password.as_bytes()),
        }
    }

    pub(crate) fn set_secret(&self, secret: &[u8]) -> Result<(), String> {
        match self {
            KeychainEntry::System(entry) => {
                #[cfg(target_os = "linux")]
                DefaultKeychainCollection::create_if_missing()?;
                entry.set_secret(secret).map_err(write_error)
            }
            #[cfg(feature = "development-secrets")]
            KeychainEntry::DevelopmentFile(path) => {
                if let Some(directory) = path.parent() {
                    std::fs::create_dir_all(directory).map_err(write_error)?;
                }
                std::fs::write(path, secret).map_err(write_error)
            }
        }
    }

    /// Removes the secret. One that is not there is already removed.
    pub(crate) fn delete_credential(&self) -> Result<(), String> {
        match self {
            KeychainEntry::System(entry) => match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(error) => Err(write_error(error)),
            },
            #[cfg(feature = "development-secrets")]
            KeychainEntry::DevelopmentFile(path) => match std::fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                Err(error) => Err(write_error(error)),
            },
        }
    }
}

/// The keychain's value, or `None` when it holds no entry.
fn missing_as_none<Value>(result: keyring::Result<Value>) -> Result<Option<Value>, String> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(read_error(error)),
    }
}

fn read_error(error: impl Display) -> String {
    format!("the keychain cannot be read: {error}")
}

fn write_error(error: impl Display) -> String {
    format!("the keychain cannot be written: {error}")
}
