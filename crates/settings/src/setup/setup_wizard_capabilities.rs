use std::sync::Arc;

use crate::{Permissions, PortalPermissions, ProviderKeyCheck};

/// What the setup wizard needs from outside its crate, which the entrypoint
/// provides.
pub struct SetupWizardCapabilities {
    pub provider_key_check: Arc<dyn ProviderKeyCheck>,
    /// `None` on a system that has no permissions to grant, which leaves out
    /// their pages.
    pub permissions: Option<Arc<dyn Permissions>>,
    /// Under Wayland, what the desktop portal asks for, in a page of its own
    /// in place of the permissions'; `None` elsewhere.
    pub portal_permissions: Option<Arc<dyn PortalPermissions>>,
    /// Called each time the wizard has saved the configuration and shows
    /// the first try, for which the desktop app must run beside it.
    pub configuration_ready: Box<dyn FnMut() + Send>,
}
