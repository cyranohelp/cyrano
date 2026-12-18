use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use cyrano_ai_support_session::Helper;
use cyrano_configuration::{HelperId, HelperRecord, HelpersFile, StoredSupportKey};
use cyrano_libwebrtc_helper_call_receiver::{PairedHelpers, UserProfile};
use cyrano_support_protocol::SupportKey;

use crate::remote_support::configured_user_profile::configured_user_profile;

/// The helpers of the helpers file who received their support key, with
/// their support keys in the keychain.
pub(crate) struct ConfiguredPairedHelpers {
    helpers_file: PathBuf,
}

impl ConfiguredPairedHelpers {
    pub(crate) fn new(helpers_file: PathBuf) -> ConfiguredPairedHelpers {
        ConfiguredPairedHelpers { helpers_file }
    }
}

impl PairedHelpers for ConfiguredPairedHelpers {
    /// Read again at each helper call, as the settings window may have
    /// changed the helpers.
    fn helpers(&self) -> Vec<Helper> {
        paired_helper_records(&self.helpers_file).into_iter().map(helper_of_record).collect()
    }

    /// The modification time of the helpers file, which every change of the
    /// helpers writes: None while there is none.
    fn helpers_changed_at(&self) -> Option<SystemTime> {
        fs::metadata(&self.helpers_file).and_then(|metadata| metadata.modified()).ok()
    }

    fn support_key(&self, helper_id: &str) -> Result<SupportKey, String> {
        let helper_id = HelperId::from_text(helper_id).ok_or("no helper has this ID")?;
        let support_key_bytes =
            StoredSupportKey::load(&helper_id)?.ok_or("the helper's support key is not in the keychain")?;
        Ok(SupportKey::from_bytes(support_key_bytes))
    }

    /// Read again at each opening, as the settings window may have changed
    /// it.
    fn user_profile(&self) -> Result<UserProfile, String> {
        configured_user_profile(&self.helpers_file)
    }
}

/// The helpers of `helpers_file` who received their support key, in the
/// file's order: none when it cannot be read, which the settings window
/// says.
pub(crate) fn paired_helper_records(helpers_file: &Path) -> Vec<HelperRecord> {
    match HelpersFile::load(helpers_file) {
        Ok(helper_records) => {
            helper_records.into_iter().filter(|helper_record| helper_record.key_received_at.is_some()).collect()
        }
        Err(error) => {
            eprintln!("cyrano: the helpers cannot be read: {error}");
            Vec::new()
        }
    }
}

fn helper_of_record(helper_record: HelperRecord) -> Helper {
    Helper {
        id: helper_record.id.to_string(),
        name: helper_record.name.into(),
        photo: helper_record.photo.map(Arc::from),
    }
}
