use std::ffi::OsStr;

/// On Linux, what the desktop session runs on: an X server, or a Wayland
/// compositor, through which the desktop app still reaches X11 by XWayland.
/// The desktop app tells it at start, from the desktop session's
/// environment: the entrypoint chooses by it each requirement implementation
/// that it changes, and the user interface how its windows stay above every
/// other. macOS has no choice to make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayServer {
    X11,
    Wayland,
}

impl DisplayServer {
    /// The display server of the desktop session that started the desktop
    /// app.
    #[cfg(not(target_os = "macos"))]
    pub fn of_desktop_session() -> DisplayServer {
        DisplayServer::of_session_variables(
            std::env::var_os("XDG_SESSION_TYPE").as_deref(),
            std::env::var_os("WAYLAND_DISPLAY").as_deref(),
        )
    }

    /// `XDG_SESSION_TYPE`, which the login manager sets for the whole
    /// session, says it when it is `wayland` or `x11`. `DISPLAY` tells
    /// nothing: GNOME on Wayland sets it too, for XWayland. A session that
    /// no login manager started, from a console or a script, may leave the
    /// session type unset, or `tty`: then `WAYLAND_DISPLAY`, the socket that
    /// a Wayland compositor gives its clients, tells whether one runs.
    /// Without either, as on a bare X server such as Xvfb, it is X11.
    fn of_session_variables(xdg_session_type: Option<&OsStr>, wayland_display: Option<&OsStr>) -> DisplayServer {
        match xdg_session_type.and_then(OsStr::to_str).unwrap_or_default() {
            "wayland" => DisplayServer::Wayland,
            "x11" => DisplayServer::X11,
            // An empty WAYLAND_DISPLAY names no socket: it is how a script
            // keeps an application of a Wayland session on XWayland.
            _ if wayland_display.is_some_and(|wayland_display| !wayland_display.is_empty()) => DisplayServer::Wayland,
            _ => DisplayServer::X11,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wayland_session_type_is_wayland() {
        // Exercise
        let display_server = DisplayServer::of_session_variables(Some(OsStr::new("wayland")), None);

        // Verify
        assert_eq!(display_server, DisplayServer::Wayland);
    }

    #[test]
    fn an_x11_session_type_is_x11_even_beside_a_wayland_display() {
        // Exercise
        let display_server =
            DisplayServer::of_session_variables(Some(OsStr::new("x11")), Some(OsStr::new("wayland-0")));

        // Verify
        assert_eq!(display_server, DisplayServer::X11);
    }

    #[test]
    fn a_tty_session_type_with_a_wayland_display_is_wayland() {
        // Exercise
        let display_server =
            DisplayServer::of_session_variables(Some(OsStr::new("tty")), Some(OsStr::new("wayland-0")));

        // Verify
        assert_eq!(display_server, DisplayServer::Wayland);
    }

    #[test]
    fn no_session_type_with_a_wayland_display_is_wayland() {
        // Exercise
        let display_server = DisplayServer::of_session_variables(None, Some(OsStr::new("wayland-0")));

        // Verify
        assert_eq!(display_server, DisplayServer::Wayland);
    }

    #[test]
    fn no_session_type_with_an_empty_wayland_display_is_x11() {
        // Exercise
        let display_server = DisplayServer::of_session_variables(None, Some(OsStr::new("")));

        // Verify
        assert_eq!(display_server, DisplayServer::X11);
    }

    #[test]
    fn no_session_type_and_no_wayland_display_is_x11() {
        // Exercise
        let display_server = DisplayServer::of_session_variables(None, None);

        // Verify
        assert_eq!(display_server, DisplayServer::X11);
    }
}
