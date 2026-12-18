use crate::GnomeShell;
use crate::gnome_shell::key_script;

/// Keys of GNOME Shell's keyboard that a test pressed.
pub struct HeldKeys<'a> {
    gnome_shell: &'a GnomeShell,
    keysyms: Vec<u32>,
    released: bool,
}

impl<'a> HeldKeys<'a> {
    pub(crate) fn new(gnome_shell: &'a GnomeShell, keysyms: &[u32]) -> HeldKeys<'a> {
        HeldKeys { gnome_shell, keysyms: keysyms.to_vec(), released: false }
    }

    /// Releases the keys, the last pressed first.
    pub fn release(mut self) {
        for keysym in self.keysyms.iter().rev() {
            self.gnome_shell.eval(&key_script(*keysym, "RELEASED"));
        }
        self.released = true;
    }

    /// Releases the keys in the order they were pressed, as a user who lets
    /// go of Shift before F12.
    pub fn release_in_pressed_order(mut self) {
        for keysym in &self.keysyms {
            self.gnome_shell.eval(&key_script(*keysym, "RELEASED"));
        }
        self.released = true;
    }
}

impl Drop for HeldKeys<'_> {
    /// Releases the keys of a test that ends without releasing them, as on a
    /// failure, without failing again: a panic while the test's panic unwinds
    /// would abort every test left.
    fn drop(&mut self) {
        if !self.released {
            for keysym in self.keysyms.iter().rev() {
                let _ = self.gnome_shell.try_eval(&key_script(*keysym, "RELEASED"));
            }
        }
    }
}
