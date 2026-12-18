use cyrano_support_protocol::{UserName, UserPhoto};

/// The user's own name and photo, which pairing and every `open` of a remote
/// support session carry to the helper's support app.
#[derive(Clone, PartialEq, Eq)]
pub struct UserProfile {
    pub name: UserName,
    pub photo: Option<UserPhoto>,
}
