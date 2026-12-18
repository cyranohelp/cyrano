use std::time::SystemTime;

use cyrano_ai_support_session::Helper;
use cyrano_support_protocol::SupportKey;

use crate::UserProfile;

/// The helpers who received their support key by pairing, with their support
/// keys, which the entrypoint keeps.
pub trait PairedHelpers: Send + Sync {
    /// The helpers who received their support key.
    fn helpers(&self) -> Vec<Helper>;

    /// When the helpers last changed, which the rooms check every second, so
    /// that a helper paired while the settings window is open finds their
    /// room joined when they call, without reading the helpers each time:
    /// None when it cannot be told.
    fn helpers_changed_at(&self) -> Option<SystemTime>;

    /// The support key of the helper of `helper_id`, asked once as the
    /// desktop app joins their room, which it keeps while it runs. It is
    /// asked on a thread of the rooms, as reading a keychain may wait.
    fn support_key(&self, helper_id: &str) -> Result<SupportKey, String>;

    /// The user's own name and photo, as they are when a remote support
    /// session opens: an error when the user has set no name, as pairing
    /// asks for it.
    fn user_profile(&self) -> Result<UserProfile, String>;
}
