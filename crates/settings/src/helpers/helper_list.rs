use cyrano_configuration::{HelperId, ShownName, UserProfile};

use crate::{Helper, Pairing};

/// The list of the user's helpers, which the helpers page shows, adds to,
/// edits and removes from, and whose helpers it gives their support key by
/// pairing. The entrypoint implements it with the configuration and the
/// support protocol, which the settings window does not import.
pub trait HelperList: Send + Sync {
    /// The helpers, in the order they were added. Reading them is quick: the
    /// window calls it on its thread.
    fn helpers(&self) -> Result<Vec<Helper>, String>;

    /// Adds a helper without a support key, and returns their ID.
    fn add(&self, name: ShownName, photo: Option<&[u8]>) -> Result<HelperId, String>;

    /// Gives the helper of `helper_id` a new name and photo.
    fn edit(&self, helper_id: HelperId, name: ShownName, photo: Option<&[u8]>) -> Result<(), String>;

    /// Removes the helper of `helper_id`, and their support key.
    fn remove(&self, helper_id: HelperId) -> Result<(), String>;

    /// Starts pairing with the helper of `helper_id`, to give them a new
    /// support key by a pairing code. It returns at once: the pairing runs in
    /// the background, and the window follows it with [`Pairing::progress`].
    fn pair(&self, helper_id: HelperId) -> Box<dyn Pairing>;

    /// The user's own name and photo, which the helpers see, or none
    /// before the user has set them.
    fn user_profile(&self) -> Result<Option<UserProfile>, String>;

    fn set_user_profile(&self, user_profile: UserProfile) -> Result<(), String>;
}
