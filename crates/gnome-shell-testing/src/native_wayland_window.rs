use std::thread;
use std::time::{Duration, Instant};

use crate::GnomeShell;

/// How long GNOME Shell may take to change a window, its animation
/// included: a move to another monitor took more than 4 s with Podman's two
/// processors, rendering in software.
const WINDOW_CHANGE_TIMEOUT: Duration = Duration::from_secs(15);
/// How long a move to the primary display may take before the window, still
/// away from it, is moved again: longer than the slowest move seen, since a
/// move asked while GNOME Shell still made another left its animation of the
/// change of size unfinished for good.
const WINDOW_MOVE_RETRY_INTERVAL: Duration = Duration::from_secs(5);
/// How long a click may take to reach the window.
const CLICK_DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);

/// The native Wayland window that `scripts/gnome-shell-tests.sh` opens,
/// maximized, with the focus: its title, and the file where it writes a line
/// for each click it receives, which the desktop session's environment
/// names.
pub struct NativeWaylandWindow {
    title: String,
    clicks_path: String,
}

impl NativeWaylandWindow {
    pub fn of_the_desktop_session() -> NativeWaylandWindow {
        NativeWaylandWindow {
            title: std::env::var("NATIVE_WAYLAND_WINDOW_TITLE").unwrap(),
            clicks_path: std::env::var("NATIVE_WAYLAND_WINDOW_CLICKS").unwrap(),
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// How many clicks it has received since it opened.
    pub fn clicks(&self) -> usize {
        std::fs::read_to_string(&self.clicks_path).map_or(0, |clicks| clicks.lines().count())
    }

    /// Its clicks once they are `expected`, or as they are when a click has
    /// had time enough to arrive.
    pub fn clicks_once(&self, expected: usize) -> usize {
        let deadline = Instant::now() + CLICK_DELIVERY_TIMEOUT;
        loop {
            let clicks = self.clicks();
            if clicks == expected || Instant::now() >= deadline {
                return clicks;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn has_focus(&self, gnome_shell: &GnomeShell) -> bool {
        gnome_shell.focus_window_title() == self.title
    }

    /// Makes it full-screen, on the monitor where it is, and waits until it
    /// is.
    pub fn make_fullscreen(&self, gnome_shell: &GnomeShell) {
        gnome_shell.eval(&format!("{} window.make_fullscreen();", self.find_window()));
        gnome_shell.wait_until(&format!("{} window.is_fullscreen()", self.find_window()), WINDOW_CHANGE_TIMEOUT);
    }

    /// Takes it out of full screen, if it is, and waits until it is not.
    pub fn unmake_fullscreen(&self, gnome_shell: &GnomeShell) {
        gnome_shell.eval(&format!("{} window.unmake_fullscreen();", self.find_window()));
        gnome_shell.wait_until(&format!("{} !window.is_fullscreen()", self.find_window()), WINDOW_CHANGE_TIMEOUT);
    }

    /// Takes it out of its maximized state, if it is, and waits until it is
    /// not.
    pub fn unmaximize(&self, gnome_shell: &GnomeShell) {
        gnome_shell.eval(&format!("{} window.unmaximize();", self.find_window()));
        gnome_shell.wait_until(&format!("{} !window.is_maximized()", self.find_window()), WINDOW_CHANGE_TIMEOUT);
    }

    /// Moves it to the primary display, out of full screen and maximized,
    /// gives it the focus, and waits until it fills the primary display's
    /// work area, and GNOME Shell has ended its animation of the change of
    /// size, whose frames a screenshot would otherwise catch: its window
    /// manager keeps that animation's state in the actor's `__animationInfo`
    /// from when the change is asked, while the actor stays frozen at its
    /// old place, until the animation ends.
    ///
    /// Right after a change of the monitors, GNOME Shell may still move the
    /// window off the primary display after the move is asked, and leave it
    /// there, as GNOME 51 did when the window was on it already: the window
    /// is moved again while it is away, once a move has had time to end.
    pub fn maximize_on_the_primary_display(&self, gnome_shell: &GnomeShell) {
        let move_script = format!(
            "{} window.unmake_fullscreen();
             window.move_to_monitor(global.display.get_primary_monitor());
             window.maximize();
             window.activate(global.get_current_time());",
            self.find_window()
        );
        let away_condition =
            format!("{} window.get_monitor() !== global.display.get_primary_monitor()", self.find_window());
        let maximized_condition = format!(
            "{} const work_area = window.get_work_area_for_monitor(global.display.get_primary_monitor());
             const frame = window.get_frame_rect();
             const buffer = window.get_buffer_rect();
             const actor = window.get_compositor_private();
             window.get_monitor() === global.display.get_primary_monitor()
                 && frame.x === work_area.x && frame.width === work_area.width
                 && actor.x === buffer.x && actor.y === buffer.y
                 && actor.__animationInfo === undefined",
            self.find_window()
        );
        let deadline = Instant::now() + WINDOW_CHANGE_TIMEOUT;
        gnome_shell.eval(&move_script);
        let mut moved_at = Instant::now();
        while gnome_shell.eval(&maximized_condition) != "true" {
            assert!(Instant::now() < deadline, "GNOME Shell never found {maximized_condition}");
            if moved_at.elapsed() >= WINDOW_MOVE_RETRY_INTERVAL && gnome_shell.eval(&away_condition) == "true" {
                gnome_shell.eval(&move_script);
                moved_at = Instant::now();
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// The script that finds the window, as `window`.
    fn find_window(&self) -> String {
        format!(
            "const window = global.get_window_actors().map(actor => actor.meta_window)
                 .find(meta_window => meta_window.get_title() === {:?});",
            self.title
        )
    }
}
