use std::thread;
use std::time::{Duration, Instant};

use crate::GnomeShell;
use crate::gnome_shell::key_script;

/// X's keysyms of the keys that answer a dialog.
const ALT_KEYSYM: u32 = 0xFFE9;
const ESCAPE_KEYSYM: u32 = 0xFF1B;
/// How long the keyboard waits between the keys that it sends, so that GTK
/// sees each as the user's.
const KEY_INTERVAL: Duration = Duration::from_millis(100);
/// How long a dialog may take to close once answered.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(10);

/// A dialog of the desktop portal, such as its "Share Screen" dialog, which a
/// test answers from the keyboard, as its user would, through a virtual
/// keyboard of GNOME Shell: with the mnemonic of its button, or Escape.
///
/// The dialogs of GNOME's portal are GTK windows of `xdg-desktop-portal-gnome`,
/// named by their title, in the language of the desktop session, English in
/// the harness.
pub struct PortalDialog<'a> {
    gnome_shell: &'a GnomeShell,
    title: String,
}

impl<'a> PortalDialog<'a> {
    /// The dialog titled `title` once it shows, or none if it does not show
    /// within `timeout`. It is given the focus, which GNOME gives a new
    /// window, so that the keys go to it.
    pub fn shown(gnome_shell: &'a GnomeShell, title: &str, timeout: Duration) -> Option<PortalDialog<'a>> {
        let deadline = Instant::now() + timeout;
        let window = format!(
            "global.get_window_actors().map(actor => actor.meta_window).find(window => window.get_title() === '{title}')"
        );
        while gnome_shell.eval(&format!("{window} !== undefined")) != "true" {
            if Instant::now() >= deadline {
                return None;
            }
            thread::sleep(Duration::from_millis(50));
        }
        gnome_shell.eval(&format!("{window}.activate(global.get_current_time())"));
        gnome_shell.wait_until(&format!("{window}?.has_focus() ?? false"), Duration::from_secs(5));
        Some(PortalDialog { gnome_shell, title: title.to_string() })
    }

    /// Presses the button whose mnemonic is `mnemonic`, the underlined
    /// letter of its label, such as `s` for "_Share", with Alt held, until
    /// the dialog closes.
    pub fn press_button(&self, mnemonic: char) {
        self.tap_until_closed(&[ALT_KEYSYM, u32::from(mnemonic)]);
    }

    /// Closes the dialog as its Cancel button would.
    pub fn cancel(&self) {
        self.tap_until_closed(&[ESCAPE_KEYSYM]);
    }

    /// Whether the dialog still shows.
    pub fn shows(&self) -> bool {
        let title = &self.title;
        self.gnome_shell
            .eval(&format!("global.get_window_actors().some(actor => actor.meta_window.get_title() === '{title}')"))
            == "true"
    }

    /// Taps `keysyms` until the dialog closes: a key may reach no window, as
    /// a new virtual keyboard's first ones, which the harness presses before
    /// the tests.
    fn tap_until_closed(&self, keysyms: &[u32]) {
        let deadline = Instant::now() + CLOSE_TIMEOUT;
        while self.shows() {
            assert!(Instant::now() < deadline, "the dialog {} never closed", self.title);
            self.tap(keysyms);
            let tapped_at = Instant::now();
            while self.shows() && tapped_at.elapsed() < Duration::from_secs(1) {
                thread::sleep(Duration::from_millis(50));
            }
        }
    }

    /// Presses `keysyms` in order, then releases them in reverse.
    fn tap(&self, keysyms: &[u32]) {
        for keysym in keysyms {
            self.gnome_shell.eval(&key_script(*keysym, "PRESSED"));
            thread::sleep(KEY_INTERVAL);
        }
        for keysym in keysyms.iter().rev() {
            self.gnome_shell.eval(&key_script(*keysym, "RELEASED"));
            thread::sleep(KEY_INTERVAL);
        }
    }
}
