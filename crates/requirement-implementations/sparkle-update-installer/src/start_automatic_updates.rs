use std::cell::RefCell;
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use cyrano_ai_support_session::PublishedState;
use dispatch2::DispatchQueue;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, NSObject};
use objc2::{MainThreadMarker, msg_send};
use objc2_foundation::{NSBundle, NSError, NSString};

use crate::silent_user_driver::silent_user_driver;
use crate::updater_delegate::updater_delegate;

thread_local! {
    /// Sparkle's updater, for as long as the desktop app runs: Sparkle stops
    /// checking once it is released.
    static UPDATER: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    /// The updater's delegate, which the updater holds weakly.
    static UPDATER_DELEGATE: RefCell<Option<Retained<NSObject>>> = const { RefCell::new(None) };
}

/// Starts Sparkle's updater of `app_bundle` once AppKit's run loop runs,
/// which then checks for a newer release every hour, and installs it while
/// `published_state`'s phase is idle, by itself or once the user says yes,
/// as the [`SparkleUpdateInstaller`](crate::SparkleUpdateInstaller) last
/// made says. Only an app that the user may replace starts it, and the
/// caller starts it only for one in /Applications: Sparkle would replace a
/// translocated copy, or one on the disk image, which the next start does not
/// run.
pub fn start_automatic_updates(published_state: &PublishedState, app_bundle: &Path) {
    let published_state = published_state.clone();
    let app_bundle = app_bundle.to_path_buf();
    DispatchQueue::main().exec_async(move || {
        if let Err(message) = start_updater(published_state, &app_bundle) {
            eprintln!("cyrano: automatic updates: {message}");
        }
    });
}

fn start_updater(published_state: PublishedState, app_bundle: &Path) -> Result<(), String> {
    let main_thread_marker = MainThreadMarker::new().ok_or("Sparkle's updater must start on the main thread")?;
    if !replaceable_by_user(app_bundle) {
        return Err("off, as replacing Cyrano needs an administrator's password".to_string());
    }
    let sparkle_path = app_bundle.join("Contents/Frameworks/Sparkle.framework");
    let sparkle_bundle = NSBundle::bundleWithPath(&NSString::from_str(&sparkle_path.to_string_lossy()))
        .ok_or_else(|| format!("found no Sparkle at {}", sparkle_path.display()))?;
    // SAFETY: loading runs the framework's initializers: those of Sparkle,
    // from the app's own bundle, which the app's signature seals.
    unsafe { sparkle_bundle.loadAndReturnError() }.map_err(|error| format!("loading Sparkle: {}", describe(&error)))?;
    let updater_class = AnyClass::get(c"SPUUpdater").ok_or("Sparkle has no SPUUpdater")?;
    let user_driver = silent_user_driver(main_thread_marker, published_state);
    let updater_delegate = updater_delegate(main_thread_marker);
    let main_bundle = NSBundle::mainBundle();
    // SAFETY: SPUUpdater's designated initializer, with the app as both the
    // bundle that it updates and the one that it relaunches.
    let updater: Option<Retained<AnyObject>> = unsafe {
        let allocated: Allocated<AnyObject> = msg_send![updater_class, alloc];
        msg_send![
            allocated,
            initWithHostBundle: &*main_bundle,
            applicationBundle: &*main_bundle,
            userDriver: &*user_driver,
            delegate: &*updater_delegate,
        ]
    };
    let updater = updater.ok_or("Sparkle made no updater")?;
    // SAFETY: SPUUpdater's `startUpdater:`, on the main thread.
    let started: Result<(), Retained<NSError>> = unsafe { msg_send![&*updater, startUpdater: _] };
    started.map_err(|error| format!("Sparkle did not start: {}", describe(&error)))?;
    UPDATER.set(Some(updater));
    UPDATER_DELEGATE.set(Some(updater_delegate));
    Ok(())
}

/// Whether the user may replace `app_bundle` without an administrator's
/// password: the user owns it, and may write in its folder. Otherwise Sparkle
/// would ask for one, in a prompt of the system that no one asked for, which
/// a user who installed nothing could not answer.
fn replaceable_by_user(app_bundle: &Path) -> bool {
    // SAFETY: getuid cannot fail.
    let user_id = unsafe { libc::getuid() };
    let owned = std::fs::metadata(app_bundle).is_ok_and(|metadata| metadata.uid() == user_id);
    let folder_writable = app_bundle
        .parent()
        .and_then(|folder| CString::new(folder.as_os_str().as_bytes()).ok())
        // SAFETY: a path that is a C string.
        .is_some_and(|folder| unsafe { libc::access(folder.as_ptr(), libc::W_OK) } == 0);
    owned && folder_writable
}

/// Has Sparkle's updater check for a newer release now, in the background,
/// as its hourly check does: on the main thread, once the updater runs.
pub(crate) fn check_for_updates_now() {
    UPDATER.with_borrow(|updater| {
        if let Some(updater) = updater {
            // SAFETY: SPUUpdater's `checkForUpdatesInBackground`, on the main
            // thread.
            let () = unsafe { msg_send![&**updater, checkForUpdatesInBackground] };
        }
    });
}

fn describe(error: &NSError) -> String {
    error.localizedDescription().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_that_the_user_owns_in_a_folder_of_theirs_is_replaceable() {
        // Setup SUT
        let folder = tempfile::tempdir().unwrap();
        let app_bundle = folder.path().join("Cyrano.app");
        std::fs::create_dir(&app_bundle).unwrap();

        // Exercise
        let replaceable = replaceable_by_user(&app_bundle);

        // Verify
        assert!(replaceable);
    }

    #[test]
    fn an_app_that_the_user_does_not_own_is_not_replaceable() {
        // Setup SUT
        let folder = tempfile::tempdir().unwrap();
        let app_bundle = folder.path().join("Cyrano.app");
        // In a folder of the user's, a bundle that root owns.
        std::os::unix::fs::symlink("/System/Applications/Calculator.app", &app_bundle).unwrap();

        // Exercise
        let replaceable = replaceable_by_user(&app_bundle);

        // Verify
        assert!(!replaceable);
    }
}
