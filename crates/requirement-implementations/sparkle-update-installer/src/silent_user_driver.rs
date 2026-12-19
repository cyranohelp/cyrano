use block2::Block;
use cyrano_ai_support_session::{Phase, PublishedState};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, Bool, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_foundation::{NSArray, NSBundle, NSError};

use crate::held_update::HeldUpdate;
use crate::update_approval::UPDATE_APPROVAL;
use crate::user_update_choice::UserUpdateChoice;

/// Sparkle's `SPUUserUpdateStageInstalling`: the update is downloaded and
/// extracted, and installs once the desktop app ends.
const USER_UPDATE_STAGE_INSTALLING: isize = 2;

struct SilentUserDriverIvars {
    published_state: PublishedState,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this class does
    // not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CyranoSilentUserDriver"]
    #[ivars = SilentUserDriverIvars]
    /// Sparkle's user driver, the `SPUUserDriver` that Sparkle tells what to
    /// show, which shows nothing: Sparkle's own windows would activate the
    /// desktop app, which ADR 2 rules out. It downloads every update that
    /// Sparkle finds, and installs one, which quits the desktop app and
    /// starts the new one, only while the desktop app is idle, as
    /// [`UserUpdateChoice`] says. When the configuration asks first, it
    /// holds its reply to an update until the user says yes, in the panel
    /// that the AI support session shows instead or in the tray menu, as
    /// [`HeldUpdate`] says. Sparkle calls it on the main thread.
    struct SilentUserDriver;

    impl SilentUserDriver {
        /// Never called, as the Info.plist's SUEnableAutomaticChecks answers
        /// it; Sparkle needs every method of the protocol all the same.
        #[unsafe(method(showUpdatePermissionRequest:reply:))]
        fn show_update_permission_request(&self, _request: &AnyObject, reply: &Block<dyn Fn(*mut AnyObject)>) {
            let Some(response_class) = AnyClass::get(c"SUUpdatePermissionResponse") else {
                return;
            };
            // SAFETY: SUUpdatePermissionResponse's designated initializer.
            let response: Option<Retained<AnyObject>> = unsafe {
                let allocated: Allocated<AnyObject> = msg_send![response_class, alloc];
                msg_send![allocated, initWithAutomaticUpdateChecks: Bool::YES, sendSystemProfile: Bool::NO]
            };
            if let Some(response) = response {
                reply.call((Retained::as_ptr(&response).cast_mut(),));
            }
        }

        #[unsafe(method(showUserInitiatedUpdateCheckWithCancellation:))]
        fn show_user_initiated_update_check(&self, _cancellation: &Block<dyn Fn()>) {}

        #[unsafe(method(showUpdateFoundWithAppcastItem:state:reply:))]
        fn show_update_found(
            &self,
            appcast_item: &AnyObject,
            state: &AnyObject,
            reply: &Block<dyn Fn(isize) + 'static>,
        ) {
            // SAFETY: SUAppcastItem's BOOL property informationOnlyUpdate, and
            // SPUUserUpdateState's NSInteger property stage.
            let (information_only, stage): (bool, isize) =
                unsafe { (msg_send![appcast_item, isInformationOnlyUpdate], msg_send![state, stage]) };
            let ready_to_install = stage == USER_UPDATE_STAGE_INSTALLING;
            if self.waits_for_approval(information_only) {
                HeldUpdate::hold(reply, ready_to_install, self.ivars().published_state.clone());
                return;
            }
            let user_update_choice = UserUpdateChoice::for_found_update(
                information_only,
                ready_to_install,
                &self.phase(),
                settings_window_or_setup_wizard_open(),
            );
            reply.call((user_update_choice as isize,));
        }

        #[unsafe(method(showUpdateReleaseNotesWithDownloadData:))]
        fn show_update_release_notes(&self, _download_data: &AnyObject) {}

        #[unsafe(method(showUpdateReleaseNotesFailedToDownloadWithError:))]
        fn show_update_release_notes_failed_to_download(&self, _error: &NSError) {}

        #[unsafe(method(showUpdateNotFoundWithError:acknowledgement:))]
        fn show_update_not_found(&self, _error: &NSError, acknowledgement: &Block<dyn Fn()>) {
            acknowledgement.call(());
        }

        #[unsafe(method(showUpdaterError:acknowledgement:))]
        fn show_updater_error(&self, error: &NSError, acknowledgement: &Block<dyn Fn()>) {
            eprintln!("cyrano: automatic updates: {}", error.localizedDescription());
            acknowledgement.call(());
        }

        #[unsafe(method(showDownloadInitiatedWithCancellation:))]
        fn show_download_initiated(&self, _cancellation: &Block<dyn Fn()>) {}

        #[unsafe(method(showDownloadDidReceiveExpectedContentLength:))]
        fn show_download_expected_content_length(&self, _expected_content_length: u64) {}

        #[unsafe(method(showDownloadDidReceiveDataOfLength:))]
        fn show_download_received_data(&self, _length: u64) {}

        #[unsafe(method(showDownloadDidStartExtractingUpdate))]
        fn show_download_started_extracting(&self) {}

        #[unsafe(method(showExtractionReceivedProgress:))]
        fn show_extraction_progress(&self, _progress: f64) {}

        #[unsafe(method(showReadyToInstallAndRelaunch:))]
        fn show_ready_to_install_and_relaunch(&self, reply: &Block<dyn Fn(isize) + 'static>) {
            if self.waits_for_approval(false) {
                HeldUpdate::hold(reply, true, self.ivars().published_state.clone());
                return;
            }
            let user_update_choice =
                UserUpdateChoice::for_ready_update(&self.phase(), settings_window_or_setup_wizard_open());
            if user_update_choice == UserUpdateChoice::Install {
                eprintln!("cyrano: automatic updates: installing an update, and starting it");
            }
            reply.call((user_update_choice as isize,));
        }

        #[unsafe(method(showInstallingUpdateWithApplicationTerminated:retryTerminatingApplication:))]
        fn show_installing_update(&self, _application_terminated: bool, _retry_terminating: &Block<dyn Fn()>) {}

        #[unsafe(method(showUpdateInstalledAndRelaunched:acknowledgement:))]
        fn show_update_installed(&self, _relaunched: bool, acknowledgement: &Block<dyn Fn()>) {
            acknowledgement.call(());
        }

        #[unsafe(method(dismissUpdateInstallation))]
        fn dismiss_update_installation(&self) {
            HeldUpdate::dismissed();
        }
    }
);

/// Sparkle's user driver, a [`SilentUserDriver`], which installs an update
/// only while `published_state`'s phase is idle.
pub(crate) fn silent_user_driver(
    main_thread_marker: MainThreadMarker,
    published_state: PublishedState,
) -> Retained<NSObject> {
    let user_driver = SilentUserDriver::alloc(main_thread_marker).set_ivars(SilentUserDriverIvars { published_state });
    // SAFETY: `init` is NSObject's designated initializer.
    let user_driver: Retained<SilentUserDriver> = unsafe { msg_send![super(user_driver), init] };
    Retained::into_super(user_driver)
}

impl SilentUserDriver {
    fn phase(&self) -> Phase {
        self.ivars().published_state.current().phase
    }

    /// Whether an update, `information_only` or not, waits for the user's
    /// yes: the configuration asks first, the user has not said yes yet since
    /// the desktop app started, nor has the server refused it, and the update
    /// is not information-only, which is dismissed anyway.
    fn waits_for_approval(&self, information_only: bool) -> bool {
        UPDATE_APPROVAL.asks_first() && !UPDATE_APPROVAL.approved() && !information_only
    }
}

/// Whether the settings window or the setup wizard is open: the processes of
/// the app other than the desktop app's, which installing would quit with it,
/// losing what the user was doing there.
pub(crate) fn settings_window_or_setup_wizard_open() -> bool {
    let Some(bundle_identifier) = NSBundle::mainBundle().bundleIdentifier() else {
        return false;
    };
    let Some(running_application_class) = AnyClass::get(c"NSRunningApplication") else {
        return false;
    };
    // SAFETY: NSRunningApplication's class method.
    let running_applications: Retained<NSArray<AnyObject>> =
        unsafe { msg_send![running_application_class, runningApplicationsWithBundleIdentifier: &*bundle_identifier] };
    let own_process_identifier = std::process::id().cast_signed();
    running_applications.iter().any(|running_application| {
        // SAFETY: NSRunningApplication's pid_t property.
        let process_identifier: i32 = unsafe { msg_send![&*running_application, processIdentifier] };
        process_identifier != own_process_identifier
    })
}
