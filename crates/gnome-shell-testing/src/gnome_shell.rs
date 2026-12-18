use std::thread;
use std::time::{Duration, Instant};

use zbus::Connection;

use crate::{HeldButton, HeldKeys};

/// Clutter's number of the left button.
const LEFT_BUTTON: u32 = 1;

/// The GNOME Shell of the desktop session, which runs in unsafe mode: its
/// pointer, through a virtual device and `org.gnome.Shell.Eval`, and its
/// session bus.
pub struct GnomeShell {
    connection: Connection,
}

impl GnomeShell {
    pub fn connect() -> GnomeShell {
        GnomeShell { connection: zbus::block_on(Connection::session()).unwrap() }
    }

    /// The desktop session's bus, for the calls that a test makes itself.
    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// Evaluates `script` in GNOME Shell, and returns its result as JSON.
    pub fn eval(&self, script: &str) -> String {
        let (success, result) = self.try_eval(script).unwrap();
        assert!(success, "GNOME Shell could not evaluate {script}: {result}");
        result
    }

    /// Whether GNOME Shell evaluated `script`, and its result or error.
    pub fn try_eval(&self, script: &str) -> zbus::Result<(bool, String)> {
        zbus::block_on(self.connection.call_method(
            Some("org.gnome.Shell"),
            "/org/gnome/Shell",
            Some("org.gnome.Shell"),
            "Eval",
            &(script,),
        ))?
        .body()
        .deserialize()
    }

    /// Moves the pointer to `(x, y)` on GNOME Shell's stage, as a mouse would.
    /// The stage is in logical pixels, unless the monitors are laid out in
    /// physical ones.
    pub fn move_pointer(&self, x: i32, y: i32) {
        // A new virtual device's first absolute motion lands at y = 0 in
        // GNOME 50's headless backend: every move is sent twice.
        self.eval(&format!(
            "{VIRTUAL_POINTER} const time = GLib.get_monotonic_time();
             pointer.notify_absolute_motion(time, {x}, {y}); pointer.notify_absolute_motion(time, {x}, {y});"
        ));
    }

    /// Presses `button`, Clutter's number of it, which stays down until the
    /// returned `HeldButton` releases it or is dropped, as when a test fails:
    /// the next test starts with every button up.
    pub fn press(&self, button: u32) -> HeldButton<'_> {
        self.eval(&format!(
            "{VIRTUAL_POINTER} pointer.notify_button(GLib.get_monotonic_time(), {button}, Clutter.ButtonState.PRESSED);"
        ));
        HeldButton::new(self, button)
    }

    pub fn release(&self, button: u32) {
        self.eval(&release_script(button));
    }

    /// Presses the keys of `keysyms`, X's keysyms, in order, on the virtual
    /// keyboard, as a user holds Shift then F12: they stay down until the
    /// returned `HeldKeys` releases them, in reverse, or is dropped.
    pub fn press_keys(&self, keysyms: &[u32]) -> HeldKeys<'_> {
        for keysym in keysyms {
            self.eval(&key_script(*keysym, "PRESSED"));
        }
        HeldKeys::new(self, keysyms)
    }

    /// Moves the pointer to `(x, y)` on the stage, and clicks the left button
    /// there.
    pub fn click(&self, x: i32, y: i32) {
        self.move_pointer(x, y);
        self.press(LEFT_BUTTON).release();
    }

    /// Clicks the left button where the pointer is, without moving it.
    pub fn click_in_place(&self) {
        self.press(LEFT_BUTTON).release();
    }

    /// Waits until `condition`, a script, evaluates to `true`, for at most
    /// `timeout`, and panics after.
    pub fn wait_until(&self, condition: &str, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while self.eval(condition) != "true" {
            assert!(Instant::now() < deadline, "GNOME Shell never found {condition}");
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// The title of the window that has the focus, or an empty string.
    pub fn focus_window_title(&self) -> String {
        let title = self.eval("global.display.focus_window?.get_title() ?? ''");
        unquoted(&title)
    }
}

/// The script that releases `button` of the virtual pointer.
pub(crate) fn release_script(button: u32) -> String {
    format!(
        "{VIRTUAL_POINTER} pointer.notify_button(GLib.get_monotonic_time(), {button}, Clutter.ButtonState.RELEASED);"
    )
}

/// The script that presses or releases the key of `keysym`, `PRESSED` or
/// `RELEASED`, on the virtual keyboard that the tests share, made once and
/// kept for every later script. `scripts/gnome-shell-tests.sh` makes it first,
/// as this does, and presses keys with it until one arrives: a new one's first
/// keys reach no application.
pub(crate) fn key_script(keysym: u32, key_state: &str) -> String {
    format!(
        "const Clutter = imports.gi.Clutter; const GLib = imports.gi.GLib;
         if (!globalThis.cyranoTestKeyboard) {{
             globalThis.cyranoTestKeyboard = global.stage.get_context().get_backend().get_default_seat()
                 .create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
         }}
         globalThis.cyranoTestKeyboard.notify_keyval(GLib.get_monotonic_time(), {keysym}, Clutter.KeyState.{key_state});"
    )
}

/// `json`, a string as `Eval` gives it, without its quotes. The titles that
/// the tests compare have no character that JSON escapes.
fn unquoted(json: &str) -> String {
    json.trim_matches('"').to_string()
}

/// Makes `pointer`, a virtual pointing device of GNOME Shell's seat, once,
/// and keeps it for every later script. `scripts/gnome-shell-tests.sh` makes
/// it first, as this does, and clicks with it until a click arrives: a new
/// one's first clicks reach no application.
const VIRTUAL_POINTER: &str = "const Clutter = imports.gi.Clutter; const GLib = imports.gi.GLib;
    if (!globalThis.cyranoTestPointer) {
        globalThis.cyranoTestPointer = global.stage.get_context().get_backend().get_default_seat()
            .create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
    }
    const pointer = globalThis.cyranoTestPointer;";
