use std::sync::Arc;

use crate::{CloudAccount, HelperList, Permissions, ProviderKeyCheck, StartAtLogin, VoiceSampleReader};

/// What the window does through the entrypoint, which its crate may not do
/// itself: the account, the network, the system's permissions, start at login,
/// the pairing with helpers and reading a voice sample aloud.
pub struct SettingsWindowCapabilities {
    pub cloud_account: Arc<dyn CloudAccount>,
    pub provider_key_check: Arc<dyn ProviderKeyCheck>,
    pub helper_list: Arc<dyn HelperList>,
    /// `None` on a system that has no permissions to grant, which leaves out
    /// the permissions page.
    pub permissions: Option<Arc<dyn Permissions>>,
    pub start_at_login: Arc<dyn StartAtLogin>,
    pub voice_sample_reader: Arc<dyn VoiceSampleReader>,
}
