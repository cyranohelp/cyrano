use std::time::{Duration, Instant};

use eframe::egui::Context;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConfigureWindowAux, ConnectionExt as _, StackMode, Window};
use x11rb::rust_connection::RustConnection;

/// How often the desktop app raises its windows again while it shows
/// anything.
const RAISE_INTERVAL: Duration = Duration::from_secs(2);

/// On X11, raises the desktop app's windows again while it shows anything:
/// as it starts showing, when one of its windows appears, and every
/// [`RAISE_INTERVAL`] after. The window manager keeps above the other windows
/// every window that asks to stay above, but stacks those in the order in
/// which they were raised: on Xubuntu, TeamViewer's panel, which stays on
/// top too, covered the panel and the overlay. A restack request only
/// changes the stacking, never the focus. While the desktop app is idle,
/// nothing is done.
pub(crate) struct RaisedWindows {
    /// When the windows were raised last, while the desktop app shows
    /// anything; `None` while it is idle, and when a window of it has just
    /// appeared.
    raised_at: Option<Instant>,
}

impl RaisedWindows {
    pub(crate) fn new() -> RaisedWindows {
        RaisedWindows { raised_at: None }
    }

    /// Raises the windows at the next call while the desktop app shows
    /// anything: a window of it has just appeared.
    pub(crate) fn raise_soon(&mut self) {
        self.raised_at = None;
    }

    /// While the desktop app `shows_anything`, raises `desktop_app_windows`,
    /// the lowest first, when they are due, and asks `context` for a frame
    /// when they are next due.
    pub(crate) fn raise_while_showing(
        &mut self,
        connection: &RustConnection,
        desktop_app_windows: &[Window],
        shows_anything: bool,
        context: &Context,
    ) -> Result<(), String> {
        if !shows_anything {
            self.raised_at = None;
            return Ok(());
        }
        let now = Instant::now();
        if let Some(raised_at) = self.raised_at
            && now < raised_at + RAISE_INTERVAL
        {
            context.request_repaint_after(raised_at + RAISE_INTERVAL - now);
            return Ok(());
        }
        self.raised_at = Some(now);
        context.request_repaint_after(RAISE_INTERVAL);
        for &window in desktop_app_windows {
            connection
                .configure_window(window, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE))
                .map_err(describe)?;
        }
        connection.flush().map_err(describe)
    }
}

fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}
