use eframe::egui::{ViewportBuilder, X11WindowType};

use crate::DisplayServer;

/// `viewport` as a window that stays above every other one, the overlay or
/// the panel, and never takes focus.
///
/// On an X server the window manager keeps it above, as always on top asks.
/// Not every X11 window manager keeps an override-redirect window above the
/// others, so it stays a window that the window manager manages, of the dock
/// type: window managers neither focus a dock, when it maps or when it is
/// clicked, nor list it in the taskbar, the pager or Alt-Tab, nor keep it out
/// of the panels' space, as they keep an ordinary window. As an ordinary
/// window, Xfwm4 listed the overlay in XFCE's window buttons and focused it,
/// and a click on its entry raised and focused it again: the keyboard then
/// went to the overlay, which ignores it. Xfwm4 puts a dock above ordinary
/// windows, and one kept above (see `ManagedWindows`) above full-screen
/// windows too.
///
/// Under Wayland the window is XWayland's: a window of Wayland itself can
/// neither stay above nor choose where it goes. Mutter confines a managed X
/// window to the work area, below the top bar and the dock, gives it focus
/// when it maps, which winit cannot refuse, and may let a focused full-screen
/// window above it. An override-redirect window is managed by nothing: it
/// stays above every window, full-screen ones too, the top bar and the dock,
/// covers whatever it is placed over, never takes focus, even when clicked,
/// and shows in neither the overview, nor Alt-Tab, nor the dash. Its title
/// and icon show nowhere. The panel, which needs no keyboard, takes clicks
/// as before.
pub(crate) fn above_every_window(viewport: ViewportBuilder, display_server: DisplayServer) -> ViewportBuilder {
    match display_server {
        DisplayServer::X11 => viewport.with_always_on_top().with_window_type(X11WindowType::Dock),
        DisplayServer::Wayland => viewport.with_override_redirect(true),
    }
}
