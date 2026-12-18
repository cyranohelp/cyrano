use crate::GnomeShell;
use crate::gnome_shell::release_script;

/// A button of GNOME Shell's pointer that a test pressed.
pub struct HeldButton<'a> {
    gnome_shell: &'a GnomeShell,
    button: u32,
    released: bool,
}

impl<'a> HeldButton<'a> {
    pub(crate) fn new(gnome_shell: &'a GnomeShell, button: u32) -> HeldButton<'a> {
        HeldButton { gnome_shell, button, released: false }
    }

    pub fn release(mut self) {
        self.gnome_shell.release(self.button);
        self.released = true;
    }
}

impl Drop for HeldButton<'_> {
    /// Releases the button of a test that ends without releasing it, as on a
    /// failure, without failing again: a panic while the test's panic unwinds
    /// would abort every test left.
    fn drop(&mut self) {
        if !self.released {
            let _ = self.gnome_shell.try_eval(&release_script(self.button));
        }
    }
}
