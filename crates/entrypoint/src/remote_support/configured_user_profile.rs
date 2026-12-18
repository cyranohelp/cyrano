use std::path::Path;

use cyrano_configuration::HelpersFile;
use cyrano_libwebrtc_helper_call_receiver::UserProfile;
use cyrano_support_protocol::{UserName, UserPhoto};

/// The user's own name and photo in `helpers_file`, as pairing and the
/// remote support sessions send them: an error before the user has set a
/// name, which the settings window asks for before the first pairing.
pub(crate) fn configured_user_profile(helpers_file: &Path) -> Result<UserProfile, String> {
    let user_profile = HelpersFile::load_user_profile(helpers_file)?.ok_or("the user has not set their name")?;
    let name = UserName::parse(user_profile.name.as_str())?;
    let photo = user_profile.photo.map(UserPhoto::parse).transpose()?;
    Ok(UserProfile { name, photo })
}
