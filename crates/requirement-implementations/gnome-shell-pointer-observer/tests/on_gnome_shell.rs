//! Tests against GNOME Shell on Wayland, with Cyrano's extension installed as
//! the `.deb` installs it. `scripts/gnome-shell-tests.sh` runs them, one at a
//! time, in a headless GNOME Shell in unsafe mode, which lets them move and
//! press its pointer, with two of Mutter's virtual monitors side by side and a
//! native Wayland window.
#![cfg(target_os = "linux")]

use std::collections::HashMap;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, RequirementError};
use cyrano_gnome_shell_pointer_observer::GnomeShellPointerObserver;
use cyrano_gnome_shell_testing::{FIRST_MONITOR_WIDTH, GnomeShell, LayoutMode, SECOND_MONITOR_WIDTH};
use zbus::OwnedVariant;

/// Clutter's numbers of the left and the right button.
const LEFT_BUTTON: u32 = 1;
const RIGHT_BUTTON: u32 = 3;

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn connecting_enables_the_extension_that_is_not_enabled() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    let cyranos_extension = CyranosExtension { gnome_shell: &gnome_shell };
    cyranos_extension.leave_the_extension_as_installed();

    // Exercise
    let pointer_observer = GnomeShellPointerObserver::connect();

    // Verify
    assert!(pointer_observer.is_ok(), "{:?}", pointer_observer.err());
    assert_eq!(cyranos_extension.extension_state(), ACTIVE_EXTENSION_STATE);
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn connecting_leaves_disabled_the_extension_that_the_user_disabled() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    let cyranos_extension = CyranosExtension { gnome_shell: &gnome_shell };
    cyranos_extension.disable_the_extension_as_the_user_would();

    // Exercise
    let pointer_observer = GnomeShellPointerObserver::connect();
    let extension_state = cyranos_extension.extension_state();
    // The user's choice forgotten at once, so that the next test finds the
    // extension as installed.
    cyranos_extension.forget_that_the_user_disabled_the_extension();

    // Verify
    assert!(pointer_observer.is_err());
    assert_eq!(extension_state, INACTIVE_EXTENSION_STATE);
}

/// `scripts/gnome-shell-tests.sh` runs this test alone, right after GNOME Shell
/// starts again with Cyrano's extension enabled and, before it, a test
/// extension that takes seconds to load, and skips it otherwise.
#[test]
#[ignore = "needs GNOME Shell starting with Cyrano's extension enabled: scripts/gnome-shell-tests.sh runs it"]
fn connecting_while_gnome_shell_loads_its_extensions_waits_for_cyranos() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    let cyranos_extension = CyranosExtension { gnome_shell: &gnome_shell };
    cyranos_extension.wait_until_gnome_shell_owns_its_name();
    assert!(!cyranos_extension.extension_answers(), "GNOME Shell had already loaded Cyrano's extension");

    // Exercise
    let pointer_observer = GnomeShellPointerObserver::connect();

    // Verify
    assert!(pointer_observer.is_ok(), "{:?}", pointer_observer.err());
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn a_pressed_left_button_is_seen_down_where_the_pointer_is() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();

    // Exercise
    gnome_shell.move_pointer(300, 200);
    let _held_button = gnome_shell.press(LEFT_BUTTON);
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 300.0, y: 200.0 },
            primary_button_down: true,
            other_button_down: false,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot,
        Ok(PointerSnapshot {
            position: PixelPoint { x: 300.0, y: 200.0 },
            primary_button_down: true,
            other_button_down: false,
            press_counts: None
        })
    );
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn a_released_left_button_is_seen_up_where_the_pointer_is() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();
    gnome_shell.move_pointer(400, 250);
    let held_button = gnome_shell.press(LEFT_BUTTON);
    // Seen down first: GNOME Shell applies injected input after the call
    // that injects it returns, so the pointer could otherwise be seen up
    // before the press had reached it.
    let pressed_pointer_snapshot = PointerSnapshot {
        position: PixelPoint { x: 400.0, y: 250.0 },
        primary_button_down: true,
        other_button_down: false,
        press_counts: None,
    };
    assert_eq!(pointer_once(&pointer_observer, pressed_pointer_snapshot), Ok(pressed_pointer_snapshot));

    // Exercise
    held_button.release();
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 400.0, y: 250.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot,
        Ok(PointerSnapshot {
            position: PixelPoint { x: 400.0, y: 250.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None
        })
    );
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn a_pressed_right_button_is_seen_as_another_button_down_where_the_pointer_is() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();

    // Exercise
    gnome_shell.move_pointer(350, 220);
    let _held_button = gnome_shell.press(RIGHT_BUTTON);
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 350.0, y: 220.0 },
            primary_button_down: false,
            other_button_down: true,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot,
        Ok(PointerSnapshot {
            position: PixelPoint { x: 350.0, y: 220.0 },
            primary_button_down: false,
            other_button_down: true,
            press_counts: None
        })
    );
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_two_in_logical_pixels_the_position_is_in_the_displays_pixels() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 2.0);
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();

    // Exercise
    gnome_shell.move_pointer(300, 200);
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 600.0, y: 400.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot.map(|pointer_snapshot| pointer_snapshot.position),
        Ok(PixelPoint { x: 600.0, y: 400.0 })
    );
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_one_and_a_half_in_logical_pixels_the_position_is_in_the_displays_pixels() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.5);
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();

    // Exercise
    gnome_shell.move_pointer(300, 200);
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 450.0, y: 300.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot.map(|pointer_snapshot| pointer_snapshot.position),
        Ok(PixelPoint { x: 450.0, y: 300.0 })
    );
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_two_in_physical_pixels_the_position_is_in_the_displays_pixels() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Physical, 2.0);
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();

    // Exercise
    gnome_shell.move_pointer(600, 400);
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 600.0, y: 400.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot.map(|pointer_snapshot| pointer_snapshot.position),
        Ok(PixelPoint { x: 600.0, y: 400.0 })
    );
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn the_position_is_measured_from_the_corner_of_the_primary_display() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    gnome_shell.make_the_first_monitor_primary();
    // The first monitor keeps its place and scale: Mutter 50 then flags both
    // primary in its display configuration, unlike GNOME Shell.
    gnome_shell.make_the_second_monitor_primary();
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();

    // Exercise
    gnome_shell.move_pointer(FIRST_MONITOR_WIDTH + 300, 200);
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 300.0, y: 200.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot.map(|pointer_snapshot| pointer_snapshot.position),
        Ok(PixelPoint { x: 300.0, y: 200.0 })
    );
}

#[test]
#[ignore = "needs GNOME Shell with Cyrano's extension: scripts/gnome-shell-tests.sh runs it"]
fn the_position_is_measured_from_the_corner_of_a_primary_display_at_a_scale_of_two() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.make_the_first_monitor_primary_right_of_the_second(2.0);
    let pointer_observer = GnomeShellPointerObserver::connect().unwrap();

    // Exercise
    gnome_shell.move_pointer(SECOND_MONITOR_WIDTH + 300, 200);
    let pointer_snapshot = pointer_once(
        &pointer_observer,
        PointerSnapshot {
            position: PixelPoint { x: 600.0, y: 400.0 },
            primary_button_down: false,
            other_button_down: false,
            press_counts: None,
        },
    );

    // Verify
    assert_eq!(
        pointer_snapshot.map(|pointer_snapshot| pointer_snapshot.position),
        Ok(PixelPoint { x: 600.0, y: 400.0 })
    );
}

/// How long an injected event may take to reach the pointer's state: GNOME
/// Shell handles input on a thread of its own.
const EVENT_DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);

/// The pointer once it is `expected`, or as it is when the injected events
/// have had time enough to arrive.
fn pointer_once(
    pointer_observer: &GnomeShellPointerObserver,
    expected: PointerSnapshot,
) -> Result<PointerSnapshot, RequirementError> {
    let deadline = Instant::now() + EVENT_DELIVERY_TIMEOUT;
    loop {
        let pointer_snapshot = pointer_observer.pointer();
        if pointer_snapshot.as_ref() == Ok(&expected) || Instant::now() >= deadline {
            return pointer_snapshot;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// The UUID of Cyrano's extension.
const EXTENSION_UUID: &str = "cyrano@cyrano.help";
/// GNOME Shell's `ExtensionState.ACTIVE`.
const ACTIVE_EXTENSION_STATE: f64 = 1.0;
/// GNOME Shell's `ExtensionState.INACTIVE`.
const INACTIVE_EXTENSION_STATE: f64 = 2.0;
/// GNOME Shell's `ExtensionState.INITIALIZED`: loaded, never enabled.
const INITIALIZED_EXTENSION_STATE: f64 = 6.0;

/// What GNOME Shell's D-Bus interfaces and settings give the tests of
/// Cyrano's extension.
struct CyranosExtension<'a> {
    gnome_shell: &'a GnomeShell,
}

impl CyranosExtension<'_> {
    /// Disables Cyrano's extension, as the user would in the Extensions app,
    /// and waits until GNOME Shell has, and until its setting
    /// `disabled-extensions`, which GNOME Shell writes after, lists it.
    fn disable_the_extension_as_the_user_would(&self) {
        let _: bool = self.extensions_call("DisableExtension", &(EXTENSION_UUID,));
        self.wait_until_the_extension_is_inactive();
        let deadline = Instant::now() + EVENT_DELIVERY_TIMEOUT;
        while !shell_setting("disabled-extensions").contains(&format!("'{EXTENSION_UUID}'")) {
            assert!(Instant::now() < deadline, "GNOME Shell did not list Cyrano's extension as disabled");
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Leaves Cyrano's extension as a newly installed one is, listed in
    /// neither `enabled-extensions` nor `disabled-extensions`, and waits until
    /// GNOME Shell has made it inactive. No other extension than Cyrano's is
    /// enabled.
    fn leave_the_extension_as_installed(&self) {
        set_shell_setting("enabled-extensions", "[]");
        set_shell_setting("disabled-extensions", "[]");
        self.wait_until_the_extension_is_inactive();
    }

    fn forget_that_the_user_disabled_the_extension(&self) {
        set_shell_setting("disabled-extensions", "[]");
    }

    fn wait_until_the_extension_is_inactive(&self) {
        let deadline = Instant::now() + EVENT_DELIVERY_TIMEOUT;
        while ![INACTIVE_EXTENSION_STATE, INITIALIZED_EXTENSION_STATE].contains(&self.extension_state()) {
            assert!(Instant::now() < deadline, "GNOME Shell did not disable Cyrano's extension");
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Waits until GNOME Shell, starting, owns its name on the session bus,
    /// as it does before gnome-session starts the applications of the login.
    fn wait_until_gnome_shell_owns_its_name(&self) {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let owned: bool = zbus::block_on(self.gnome_shell.connection().call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "NameHasOwner",
                &("org.gnome.Shell",),
            ))
            .unwrap()
            .body()
            .deserialize()
            .unwrap();
            if owned {
                return;
            }
            assert!(Instant::now() < deadline, "GNOME Shell did not start");
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Whether Cyrano's extension answers on the session bus.
    fn extension_answers(&self) -> bool {
        zbus::block_on(self.gnome_shell.connection().call_method(
            Some("help.cyrano.GnomeShellExtension"),
            "/help/cyrano/GnomeShellExtension",
            Some("help.cyrano.GnomeShellExtension.Pointer"),
            "GetPointer",
            &(),
        ))
        .is_ok()
    }

    /// GNOME Shell's `ExtensionState` of Cyrano's extension.
    fn extension_state(&self) -> f64 {
        let information: HashMap<String, OwnedVariant> = self.extensions_call("GetExtensionInfo", &(EXTENSION_UUID,));
        information["state"].downcast_ref::<f64>().unwrap()
    }

    fn extensions_call<R: for<'d> zbus::wire::DynamicDeserialize<'d>>(&self, method: &str, body: &(&str,)) -> R {
        zbus::block_on(self.gnome_shell.connection().call_method(
            Some("org.gnome.Shell"),
            "/org/gnome/Shell",
            Some("org.gnome.Shell.Extensions"),
            method,
            body,
        ))
        .unwrap()
        .body()
        .deserialize()
        .unwrap()
    }
}

/// Sets `key` of GNOME Shell's settings to `value`, as GNOME Shell's own
/// D-Bus interfaces have no way to.
fn set_shell_setting(key: &str, value: &str) {
    let status = Command::new("gsettings").args(["set", "org.gnome.shell", key, value]).status().unwrap();
    assert!(status.success(), "gsettings could not set {key}");
}

/// `key` of GNOME Shell's settings, as `gsettings get` prints it.
fn shell_setting(key: &str) -> String {
    let output = Command::new("gsettings").args(["get", "org.gnome.shell", key]).output().unwrap();
    assert!(output.status.success(), "gsettings could not get {key}");
    String::from_utf8(output.stdout).unwrap()
}
