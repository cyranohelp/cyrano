use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use cyrano_configuration::{HelperId, ShownName};

use crate::helpers::helpers_notice::HelpersNotice;
use crate::{Helper, HelperList, Pairing, PairingProgress};

/// How long a row stays green after its helper received the key.
const KEY_RECEIVED_SHOWN_FOR: Duration = Duration::from_millis(2500);

/// The row being edited: a new helper's, or an existing one's.
pub(crate) struct Draft {
    /// `None` for a new helper.
    pub(crate) id: Option<HelperId>,
    /// As the field shows it: `ShownName::of_typed` makes the name kept of it.
    pub(crate) name: String,
    pub(crate) photo: Option<Arc<[u8]>>,
    /// Whether its name's field takes the focus on the next frame.
    pub(crate) name_focus_requested: bool,
}

/// The pairing running, of one helper at a time.
struct RunningPairing {
    pub(crate) helper_id: HelperId,
    pub(crate) pairing: Box<dyn Pairing>,
    /// `None` until the relay server has given a nameplate.
    pub(crate) pairing_code: Option<String>,
}

/// What a helper's row shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowState {
    /// Added, without their support key yet.
    Pending,
    /// The pairing code, once there is one, which they type in the support
    /// app.
    PairingCodeShown { pairing_code: Option<String> },
    /// They have just received their support key.
    KeyReceived,
    /// They have had their support key since `key_received_at`.
    KeySince { key_received_at: SystemTime },
}

/// The helpers page's state: the helpers, the row being
/// edited, and the pairing running.
pub(crate) struct HelpersState {
    helper_list: Arc<dyn HelperList>,
    /// `Err` when they could not be read.
    pub(crate) helpers: Result<Vec<Helper>, String>,
    pub(crate) draft: Option<Draft>,
    running_pairing: Option<RunningPairing>,
    /// The helper who has just received their key, and since when.
    key_received: Option<(HelperId, Instant)>,
    pub(crate) notice: Option<HelpersNotice>,
}

impl HelpersState {
    pub(crate) fn new(helper_list: Arc<dyn HelperList>) -> HelpersState {
        HelpersState {
            helpers: helper_list.helpers(),
            helper_list,
            draft: None,
            running_pairing: None,
            key_received: None,
            notice: None,
        }
    }

    /// What the row of `helper` shows, unless it is being edited.
    pub(crate) fn row_state(&self, helper: &Helper) -> RowState {
        if let Some(running_pairing) =
            self.running_pairing.as_ref().filter(|running_pairing| running_pairing.helper_id == helper.id)
        {
            return RowState::PairingCodeShown { pairing_code: running_pairing.pairing_code.clone() };
        }
        if self.key_received.as_ref().is_some_and(|(id, _)| *id == helper.id) {
            return RowState::KeyReceived;
        }
        match helper.key_received_at {
            Some(key_received_at) => RowState::KeySince { key_received_at },
            None => RowState::Pending,
        }
    }

    /// Opens a new row, with the focus on its name. With one open already,
    /// which keeps what was typed, it moves the focus back to its name, so
    /// that the button never seems to do nothing.
    pub(crate) fn start_adding(&mut self) {
        match &mut self.draft {
            Some(draft @ Draft { id: None, .. }) => draft.name_focus_requested = true,
            Some(Draft { id: Some(_), .. }) | None => {
                self.draft = Some(Draft { id: None, name: String::new(), photo: None, name_focus_requested: true });
                self.notice = None;
            }
        }
    }

    pub(crate) fn start_editing(&mut self, helper_id: HelperId) {
        let Ok(helpers) = &self.helpers else {
            return;
        };
        if let Some(helper) = helpers.iter().find(|helper| helper.id == helper_id) {
            let (name, photo) = (helper.name.to_string(), helper.photo.clone());
            self.draft = Some(Draft { id: Some(helper_id), name, photo, name_focus_requested: true });
            self.notice = None;
        }
    }

    pub(crate) fn cancel_draft(&mut self) {
        self.draft = None;
        self.notice = None;
    }

    /// Takes the photo made of the picture that the user picked, or says
    /// that it could not be made.
    pub(crate) fn set_draft_photo(&mut self, photo: Result<Vec<u8>, String>) {
        match (photo, &mut self.draft) {
            (Ok(photo), Some(draft)) => {
                draft.photo = Some(photo.into());
                self.notice = None;
            }
            (Ok(_), None) => {}
            (Err(error), _) => {
                eprintln!("cyrano: the picture cannot be made a photo: {error}");
                self.notice = Some(HelpersNotice::PhotoUnreadable);
            }
        }
    }

    /// Saves the draft of an existing helper.
    pub(crate) fn save_draft(&mut self) {
        let Some(Draft { id: Some(id), name, photo, .. }) = &self.draft else {
            return;
        };
        let Some(name) = ShownName::of_typed(name) else {
            return;
        };
        match self.helper_list.edit(*id, name, photo.as_deref()) {
            Ok(()) => {
                self.draft = None;
                self.notice = None;
            }
            Err(error) => self.failed(&error),
        }
        self.helpers = self.helper_list.helpers();
    }

    /// Adds the new helper of the draft, and starts the pairing of their
    /// support key at once.
    pub(crate) fn add_with_pairing_code(&mut self) {
        let Some(Draft { id: None, name, photo, .. }) = &self.draft else {
            return;
        };
        let Some(name) = ShownName::of_typed(name) else {
            return;
        };
        let added = self.helper_list.add(name, photo.as_deref());
        self.helpers = self.helper_list.helpers();
        match added {
            Ok(helper_id) => {
                self.draft = None;
                self.notice = None;
                self.generate_pairing_code(helper_id);
            }
            Err(error) => self.failed(&error),
        }
    }

    /// Starts pairing with the helper of `helper_id`, to give them a new
    /// support key, in place of any other pairing running.
    pub(crate) fn generate_pairing_code(&mut self, helper_id: HelperId) {
        let pairing = self.helper_list.pair(helper_id);
        self.running_pairing = Some(RunningPairing { helper_id, pairing, pairing_code: None });
        self.notice = None;
    }

    /// Cancels the pairing: the helper stays pending.
    pub(crate) fn close_pairing_code(&mut self) {
        self.running_pairing = None;
    }

    pub(crate) fn remove(&mut self, helper_id: HelperId) {
        if self.running_pairing.as_ref().is_some_and(|running_pairing| running_pairing.helper_id == helper_id) {
            self.running_pairing = None;
        }
        if self.draft.as_ref().is_some_and(|draft| draft.id == Some(helper_id)) {
            self.draft = None;
        }
        self.notice = match self.helper_list.remove(helper_id) {
            Ok(()) => None,
            Err(error) => {
                eprintln!("cyrano: the helper cannot be removed: {error}");
                Some(HelpersNotice::RemoveFailed)
            }
        };
        self.helpers = self.helper_list.helpers();
    }

    /// Whether a pairing runs, or a row shows that its helper has just
    /// received the key, which the window follows on every frame.
    pub(crate) fn following(&self) -> bool {
        self.running_pairing.is_some() || self.key_received.is_some()
    }

    /// Follows the running pairing, and turns a row that shows the key
    /// received to the key's date once it has shown long enough, at `now`.
    pub(crate) fn update(&mut self, now: Instant) {
        if self.key_received.as_ref().is_some_and(|(_, since)| now.duration_since(*since) >= KEY_RECEIVED_SHOWN_FOR) {
            self.key_received = None;
        }
        let Some(running_pairing) = &mut self.running_pairing else {
            return;
        };
        match running_pairing.pairing.progress() {
            PairingProgress::Connecting => {}
            PairingProgress::PairingCodeShown { pairing_code } => running_pairing.pairing_code = Some(pairing_code),
            PairingProgress::KeyReceived => {
                self.key_received = self.running_pairing.take().map(|running_pairing| (running_pairing.helper_id, now));
                self.helpers = self.helper_list.helpers();
            }
            PairingProgress::Expired => {
                self.running_pairing = None;
                self.notice = Some(HelpersNotice::PairingExpired);
            }
            PairingProgress::WrongPairingCode => {
                self.running_pairing = None;
                self.notice = Some(HelpersNotice::WrongPairingCode);
            }
            PairingProgress::Failed => {
                self.running_pairing = None;
                self.notice = Some(HelpersNotice::PairingFailed);
            }
        }
    }

    fn failed(&mut self, error: &str) {
        eprintln!("cyrano: the helper cannot be saved: {error}");
        self.notice = Some(HelpersNotice::SaveFailed);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Mutex, MutexGuard};
    use std::time::UNIX_EPOCH;

    use cyrano_configuration::UserProfile;

    use super::*;

    /// What the scripted helper list holds, and the progress its pairings
    /// report.
    #[derive(Default)]
    struct HelperListScript {
        helpers: Vec<Helper>,
        progress: Option<PairingProgress>,
        paired_helper_ids: Vec<HelperId>,
        cancelled_pairings: usize,
        user_profile: Option<UserProfile>,
    }

    /// A helper list that keeps its helpers in memory, and whose pairings
    /// report the progress its test sets.
    #[derive(Clone, Default)]
    struct ScriptedHelperList(Arc<Mutex<HelperListScript>>);

    impl ScriptedHelperList {
        fn script(&self) -> MutexGuard<'_, HelperListScript> {
            self.0.lock().unwrap()
        }
    }

    impl HelperList for ScriptedHelperList {
        fn helpers(&self) -> Result<Vec<Helper>, String> {
            Ok(self.script().helpers.clone())
        }

        fn add(&self, name: ShownName, photo: Option<&[u8]>) -> Result<HelperId, String> {
            let helper_id = HelperId::generate()?;
            let helper = Helper { id: helper_id, name, photo: photo.map(Arc::from), key_received_at: None };
            self.script().helpers.push(helper);
            Ok(helper_id)
        }

        fn edit(&self, helper_id: HelperId, name: ShownName, photo: Option<&[u8]>) -> Result<(), String> {
            for helper in self.script().helpers.iter_mut().filter(|helper| helper.id == helper_id) {
                helper.name = name.clone();
                helper.photo = photo.map(Arc::from);
            }
            Ok(())
        }

        fn remove(&self, helper_id: HelperId) -> Result<(), String> {
            self.script().helpers.retain(|helper| helper.id != helper_id);
            Ok(())
        }

        fn pair(&self, helper_id: HelperId) -> Box<dyn Pairing> {
            self.script().paired_helper_ids.push(helper_id);
            Box::new(ScriptedPairing(self.clone()))
        }

        fn user_profile(&self) -> Result<Option<UserProfile>, String> {
            Ok(self.script().user_profile.clone())
        }

        fn set_user_profile(&self, user_profile: UserProfile) -> Result<(), String> {
            self.script().user_profile = Some(user_profile);
            Ok(())
        }
    }

    struct ScriptedPairing(ScriptedHelperList);

    impl Pairing for ScriptedPairing {
        fn progress(&self) -> PairingProgress {
            self.0.script().progress.clone().unwrap_or(PairingProgress::Connecting)
        }
    }

    impl Drop for ScriptedPairing {
        fn drop(&mut self) {
            self.0.script().cancelled_pairings += 1;
        }
    }

    #[test]
    fn generating_the_pairing_code_of_a_new_row_adds_the_helper() {
        // Setup SUT
        let scripted_helper_list = ScriptedHelperList::default();
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.start_adding();

        // Exercise
        helpers_state.draft.as_mut().unwrap().name = "  Andrea ".to_string();
        helpers_state.add_with_pairing_code();

        // Verify
        let names: Vec<String> =
            scripted_helper_list.script().helpers.iter().map(|helper| helper.name.to_string()).collect();
        assert_eq!(names, vec!["Andrea".to_string()]);
    }

    #[test]
    fn generating_the_pairing_code_of_a_new_row_starts_the_pairing_of_the_new_helper() {
        // Setup SUT
        let scripted_helper_list = ScriptedHelperList::default();
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.start_adding();

        // Exercise
        helpers_state.draft.as_mut().unwrap().name = "Andrea".to_string();
        helpers_state.add_with_pairing_code();

        // Verify
        let script = scripted_helper_list.script();
        assert_eq!(script.paired_helper_ids, vec![script.helpers[0].id]);
    }

    #[test]
    fn a_new_row_without_a_name_adds_no_one() {
        // Setup SUT
        let scripted_helper_list = ScriptedHelperList::default();
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.start_adding();

        // Exercise
        helpers_state.draft.as_mut().unwrap().name = " ".to_string();
        helpers_state.add_with_pairing_code();

        // Verify
        assert!(scripted_helper_list.script().helpers.is_empty());
    }

    #[test]
    fn adding_again_while_a_new_row_is_open_keeps_what_was_typed() {
        // Setup SUT
        let mut helpers_state = HelpersState::new(Arc::new(ScriptedHelperList::default()));
        helpers_state.start_adding();
        helpers_state.draft.as_mut().unwrap().name = "Andr".to_string();

        // Exercise
        helpers_state.start_adding();

        // Verify
        assert_eq!(helpers_state.draft.unwrap().name, "Andr");
    }

    #[test]
    fn adding_again_while_a_new_row_is_open_puts_the_focus_back_on_its_name() {
        // Setup SUT
        let mut helpers_state = HelpersState::new(Arc::new(ScriptedHelperList::default()));
        helpers_state.start_adding();
        let draft = helpers_state.draft.as_mut().unwrap();
        draft.name = "Andr".to_string();
        draft.name_focus_requested = false;

        // Exercise
        helpers_state.start_adding();

        // Verify
        assert!(helpers_state.draft.unwrap().name_focus_requested);
    }

    #[test]
    fn the_pairing_code_shows_in_the_row_once_the_relay_server_gives_it() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        scripted_helper_list.script().progress =
            Some(PairingProgress::PairingCodeShown { pairing_code: "482 913 075".to_string() });
        helpers_state.update(Instant::now());

        // Verify
        let helper = Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        };
        assert_eq!(
            helpers_state.row_state(&helper),
            RowState::PairingCodeShown { pairing_code: Some("482 913 075".to_string()) }
        );
    }

    #[test]
    fn receiving_the_key_shows_the_row_key_received() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        scripted_helper_list.script().helpers[0].key_received_at = Some(UNIX_EPOCH);
        scripted_helper_list.script().progress = Some(PairingProgress::KeyReceived);
        helpers_state.update(Instant::now());

        // Verify
        let helper = helpers_state.helpers.clone().unwrap().remove(0);
        assert_eq!(helpers_state.row_state(&helper), RowState::KeyReceived);
    }

    #[test]
    fn the_row_shows_since_when_the_helper_has_the_key_two_and_a_half_seconds_after_receiving_it() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);
        scripted_helper_list.script().helpers[0].key_received_at = Some(UNIX_EPOCH);
        scripted_helper_list.script().progress = Some(PairingProgress::KeyReceived);
        let key_received_instant = Instant::now();
        helpers_state.update(key_received_instant);

        // Exercise
        helpers_state.update(key_received_instant + Duration::from_millis(2500));

        // Verify
        let helper = helpers_state.helpers.clone().unwrap().remove(0);
        assert_eq!(helpers_state.row_state(&helper), RowState::KeySince { key_received_at: UNIX_EPOCH });
    }

    #[test]
    fn closing_the_pairing_code_returns_the_row_to_pending() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);
        scripted_helper_list.script().progress =
            Some(PairingProgress::PairingCodeShown { pairing_code: "482 913 075".to_string() });
        helpers_state.update(Instant::now());

        // Exercise
        helpers_state.close_pairing_code();

        // Verify
        let helper = Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        };
        assert_eq!(helpers_state.row_state(&helper), RowState::Pending);
    }

    #[test]
    fn closing_the_pairing_code_cancels_the_pairing() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        helpers_state.close_pairing_code();

        // Verify
        assert_eq!(scripted_helper_list.script().cancelled_pairings, 1);
    }

    #[test]
    fn an_expired_pairing_code_returns_the_row_to_pending() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        scripted_helper_list.script().progress = Some(PairingProgress::Expired);
        helpers_state.update(Instant::now());

        // Verify
        let helper = Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        };
        assert_eq!(helpers_state.row_state(&helper), RowState::Pending);
    }

    #[test]
    fn an_expired_pairing_code_says_to_generate_a_new_one() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        scripted_helper_list.script().progress = Some(PairingProgress::Expired);
        helpers_state.update(Instant::now());

        // Verify
        assert_eq!(helpers_state.notice, Some(HelpersNotice::PairingExpired));
    }

    #[test]
    fn a_wrong_pairing_code_returns_the_row_to_pending() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        scripted_helper_list.script().progress = Some(PairingProgress::WrongPairingCode);
        helpers_state.update(Instant::now());

        // Verify
        let helper = Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        };
        assert_eq!(helpers_state.row_state(&helper), RowState::Pending);
    }

    #[test]
    fn a_wrong_pairing_code_says_so_rather_than_that_the_code_expired() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        scripted_helper_list.script().progress = Some(PairingProgress::WrongPairingCode);
        helpers_state.update(Instant::now());

        // Verify
        assert_eq!(helpers_state.notice, Some(HelpersNotice::WrongPairingCode));
    }

    #[test]
    fn a_failed_pairing_says_so() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.generate_pairing_code(andrea_id);

        // Exercise
        scripted_helper_list.script().progress = Some(PairingProgress::Failed);
        helpers_state.update(Instant::now());

        // Verify
        assert_eq!(helpers_state.notice, Some(HelpersNotice::PairingFailed));
    }

    #[test]
    fn saving_an_edited_helper_gives_them_the_new_name() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));
        helpers_state.start_editing(andrea_id);

        // Exercise
        helpers_state.draft.as_mut().unwrap().name = "Andrea Rossi".to_string();
        helpers_state.save_draft();

        // Verify
        assert_eq!(scripted_helper_list.script().helpers[0].name.as_str(), "Andrea Rossi");
    }

    #[test]
    fn a_picked_photo_goes_to_the_draft() {
        // Setup SUT
        let mut helpers_state = HelpersState::new(Arc::new(ScriptedHelperList::default()));
        helpers_state.start_adding();

        // Exercise
        helpers_state.set_draft_photo(Ok(vec![0xFF, 0xD8, 0xFF, 0xD9]));

        // Verify
        assert_eq!(helpers_state.draft.unwrap().photo.as_deref(), Some([0xFF, 0xD8, 0xFF, 0xD9].as_slice()));
    }

    #[test]
    fn removing_a_helper_lists_them_no_more() {
        // Setup SUT
        let andrea_id = HelperId::generate().unwrap();
        let marta_id = HelperId::generate().unwrap();
        let scripted_helper_list = ScriptedHelperList::default();
        scripted_helper_list.script().helpers.push(Helper {
            id: andrea_id,
            name: ShownName::try_from("Andrea".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        scripted_helper_list.script().helpers.push(Helper {
            id: marta_id,
            name: ShownName::try_from("Marta".to_string()).unwrap(),
            photo: None,
            key_received_at: None,
        });
        let mut helpers_state = HelpersState::new(Arc::new(scripted_helper_list.clone()));

        // Exercise
        helpers_state.remove(andrea_id);

        // Verify
        assert_eq!(
            helpers_state.helpers,
            Ok(vec![Helper {
                id: marta_id,
                name: ShownName::try_from("Marta".to_string()).unwrap(),
                photo: None,
                key_received_at: None
            }])
        );
    }
}
