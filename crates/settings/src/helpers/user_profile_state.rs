use std::sync::Arc;

use cyrano_configuration::{ShownName, UserProfile};

use crate::HelperList;

/// What the user's own row says about the last thing that went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UserProfileNotice {
    /// A pairing was asked for before the user saved their name, which
    /// pairing gives the helper.
    NameNeeded,
    /// The picture that the user picked cannot be read, or made small enough.
    PhotoUnreadable,
    SaveFailed,
}

/// The helpers page's row of the user's own name and photo, which their
/// helpers see: as saved, and as the user edits it.
pub(crate) struct UserProfileState {
    helper_list: Arc<dyn HelperList>,
    saved_user_profile: Option<UserProfile>,
    /// As the field shows it: `ShownName::of_typed` makes the name kept of it.
    pub(crate) name: String,
    pub(crate) photo: Option<Arc<[u8]>>,
    pub(crate) notice: Option<UserProfileNotice>,
}

impl UserProfileState {
    pub(crate) fn new(helper_list: Arc<dyn HelperList>) -> UserProfileState {
        let saved_user_profile = helper_list.user_profile().unwrap_or_else(|error| {
            eprintln!("cyrano: the user's name cannot be read: {error}");
            None
        });
        let name = saved_user_profile.as_ref().map(|user_profile| user_profile.name.to_string()).unwrap_or_default();
        let photo = saved_user_profile.as_ref().and_then(|user_profile| user_profile.photo.clone()).map(Arc::from);
        UserProfileState { helper_list, saved_user_profile, name, photo, notice: None }
    }

    /// Whether the user has saved a name, which pairing needs. Asking when
    /// they have not tells them to.
    pub(crate) fn name_saved(&mut self) -> bool {
        let name_saved = self.saved_user_profile.is_some();
        if !name_saved {
            self.notice = Some(UserProfileNotice::NameNeeded);
        }
        name_saved
    }

    /// Whether the row differs from what is saved, with a name to save.
    pub(crate) fn changed(&self) -> bool {
        let Some(name) = ShownName::of_typed(&self.name) else {
            return false;
        };
        self.saved_user_profile.as_ref().is_none_or(|saved_user_profile| {
            saved_user_profile.name != name || saved_user_profile.photo.as_deref() != self.photo.as_deref()
        })
    }

    /// Takes the photo made of the picture that the user picked, or says
    /// that it could not be made.
    pub(crate) fn set_photo(&mut self, photo: Result<Vec<u8>, String>) {
        match photo {
            Ok(photo) => {
                self.photo = Some(photo.into());
                self.notice = None;
            }
            Err(error) => {
                eprintln!("cyrano: the picture cannot be made a photo: {error}");
                self.notice = Some(UserProfileNotice::PhotoUnreadable);
            }
        }
    }

    pub(crate) fn save(&mut self) {
        let Some(name) = ShownName::of_typed(&self.name) else {
            return;
        };
        let user_profile = UserProfile { name, photo: self.photo.as_deref().map(<[u8]>::to_vec) };
        match self.helper_list.set_user_profile(user_profile.clone()) {
            Ok(()) => {
                self.name = user_profile.name.to_string();
                self.saved_user_profile = Some(user_profile);
                self.notice = None;
            }
            Err(error) => {
                eprintln!("cyrano: the user's name cannot be saved: {error}");
                self.notice = Some(UserProfileNotice::SaveFailed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use cyrano_configuration::HelperId;

    use super::*;
    use crate::{Helper, Pairing};

    /// A helper list that keeps only the user's profile, in memory.
    #[derive(Default)]
    struct UserProfileHelperList(Mutex<Option<UserProfile>>);

    impl HelperList for UserProfileHelperList {
        fn helpers(&self) -> Result<Vec<Helper>, String> {
            Ok(Vec::new())
        }

        fn add(&self, _name: ShownName, _photo: Option<&[u8]>) -> Result<HelperId, String> {
            Err("no helpers here".to_string())
        }

        fn edit(&self, _helper_id: HelperId, _name: ShownName, _photo: Option<&[u8]>) -> Result<(), String> {
            Err("no helpers here".to_string())
        }

        fn remove(&self, _helper_id: HelperId) -> Result<(), String> {
            Err("no helpers here".to_string())
        }

        fn pair(&self, _helper_id: HelperId) -> Box<dyn Pairing> {
            panic!("no helpers here")
        }

        fn user_profile(&self) -> Result<Option<UserProfile>, String> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn set_user_profile(&self, user_profile: UserProfile) -> Result<(), String> {
            *self.0.lock().unwrap() = Some(user_profile);
            Ok(())
        }
    }

    #[test]
    fn saving_keeps_the_trimmed_name() {
        // Setup SUT
        let helper_list = Arc::new(UserProfileHelperList::default());
        let mut user_profile_state = UserProfileState::new(Arc::clone(&helper_list) as Arc<dyn HelperList>);

        // Exercise
        user_profile_state.name = "  Goda ".to_string();
        user_profile_state.save();

        // Verify
        assert_eq!(
            helper_list.user_profile(),
            Ok(Some(UserProfile { name: ShownName::try_from("Goda".to_string()).unwrap(), photo: None }))
        );
    }

    #[test]
    fn asking_for_the_name_before_it_is_saved_tells_the_user_to_save_it() {
        // Setup SUT
        let mut user_profile_state = UserProfileState::new(Arc::new(UserProfileHelperList::default()));

        // Exercise
        let name_saved = user_profile_state.name_saved();

        // Verify
        assert_eq!((name_saved, user_profile_state.notice), (false, Some(UserProfileNotice::NameNeeded)));
    }

    #[test]
    fn a_saved_name_left_as_it_is_has_nothing_to_save() {
        // Setup SUT
        let helper_list = UserProfileHelperList::default();
        helper_list
            .set_user_profile(UserProfile { name: ShownName::try_from("Goda".to_string()).unwrap(), photo: None })
            .unwrap();

        // Exercise
        let user_profile_state = UserProfileState::new(Arc::new(helper_list));

        // Verify
        assert!(!user_profile_state.changed());
    }
}
