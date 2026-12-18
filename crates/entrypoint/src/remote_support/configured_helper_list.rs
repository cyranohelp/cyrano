use std::path::PathBuf;
use std::sync::Arc;

use cyrano_configuration::{HelperId, HelperRecord, HelpersFile, RelayUrl, ShownName, StoredSupportKey, UserProfile};
use cyrano_settings::{Helper, HelperList, Pairing};

use crate::remote_support::relay_pairing::RelayPairing;

/// The settings window's helper list: the helpers of the helpers file, with
/// their support keys in the keychain, given by pairing through the relay
/// server at `relay_url`.
pub(crate) struct ConfiguredHelperList {
    helpers_file: PathBuf,
    relay_url: RelayUrl,
}

impl ConfiguredHelperList {
    pub(crate) fn new(helpers_file: PathBuf, relay_url: RelayUrl) -> ConfiguredHelperList {
        ConfiguredHelperList { helpers_file, relay_url }
    }
}

impl HelperList for ConfiguredHelperList {
    fn helpers(&self) -> Result<Vec<Helper>, String> {
        let helper_records = HelpersFile::load(&self.helpers_file)?;
        Ok(helper_records
            .into_iter()
            .map(|helper_record| Helper {
                id: helper_record.id,
                name: helper_record.name,
                photo: helper_record.photo.map(Arc::from),
                key_received_at: helper_record.key_received_at,
            })
            .collect())
    }

    fn add(&self, name: ShownName, photo: Option<&[u8]>) -> Result<HelperId, String> {
        let helper_id = HelperId::generate()?;
        let helper_record =
            HelperRecord { id: helper_id, name, photo: photo.map(<[u8]>::to_vec), key_received_at: None };
        HelpersFile::add(helper_record, &self.helpers_file)?;
        Ok(helper_id)
    }

    fn edit(&self, helper_id: HelperId, name: ShownName, photo: Option<&[u8]>) -> Result<(), String> {
        HelpersFile::edit(&helper_id, name, photo.map(<[u8]>::to_vec), &self.helpers_file)
    }

    /// Removes the helper, then their support key: a key left behind
    /// opens no remote support session without its helper.
    fn remove(&self, helper_id: HelperId) -> Result<(), String> {
        HelpersFile::remove(&helper_id, &self.helpers_file)?;
        StoredSupportKey::delete(&helper_id)
    }

    fn pair(&self, helper_id: HelperId) -> Box<dyn Pairing> {
        Box::new(RelayPairing::start(helper_id, self.relay_url.clone(), self.helpers_file.clone()))
    }

    fn user_profile(&self) -> Result<Option<UserProfile>, String> {
        HelpersFile::load_user_profile(&self.helpers_file)
    }

    fn set_user_profile(&self, user_profile: UserProfile) -> Result<(), String> {
        HelpersFile::set_user_profile(user_profile, &self.helpers_file)
    }
}
