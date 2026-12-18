use std::collections::HashSet;
use std::time::{Duration, Instant};

use eframe::egui::{Context, ViewportCommand, WindowLevel};
use x11rb::connection::Connection;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ClipOrdering, ConnectionExt as _, EventMask, Rectangle, Window,
};
use x11rb::rust_connection::RustConnection;

use crate::eframe_host::overlay_window::overlay_window;
use crate::eframe_host::raised_windows::RaisedWindows;

/// How often to look again whether the window manager manages the overlay.
const MANAGEMENT_POLL_INTERVAL: Duration = Duration::from_millis(20);
/// How long to look: on an X server without a window manager, such as the
/// install tests' Xvfb, no window manager ever manages the overlay, and
/// nothing ignores winit's requests.
const MANAGEMENT_WAIT: Duration = Duration::from_secs(5);
/// A bounding shape larger than any window: the window shows whole, and
/// window managers count it as shaped.
const WHOLE_WINDOW: Rectangle = Rectangle { x: 0, y: 0, width: u16::MAX, height: u16::MAX };

/// On X11, what the desktop app asks of the window manager about its windows
/// once it manages them, which it ignores or does otherwise before.
///
/// The window manager manages the overlay once it has set its `WM_STATE`.
/// eframe maps the overlay only after painting its first frame, while winit
/// asks to keep the overlay above, and makes it let clicks through, as it
/// creates the window:
/// - The request to keep it above, about a window not managed yet, is
///   ignored: Xfwm4 left the overlay below full-screen windows.
/// - Xfwm4 puts each window that it manages in a frame of its own, and gives
///   the frame the window's input shape only when the shape changes, after it
///   manages the window: the overlay's frame took every click on the screen,
///   which no window under the overlay then received. Setting the overlay's
///   input shape again, once managed, gives it to the frame.
///
/// Xfwm4 draws a drop shadow around a window of the dock type, as both
/// windows are (see `above_every_window`), where the user keeps dock shadows
/// on, as Xfwm4 does by default and Xubuntu does not, unless the window is
/// shaped: from its first move or resize, the panel had a dark rectangle
/// around it, and the overlay one on any monitor beside its own. Under Xfwm4,
/// each window of the desktop app that it lists gets a bounding shape of the
/// whole window, which Xfwm4 follows as the window resizes. Under no other
/// window manager: Mutter before GNOME 50 keeps a shaped window's region at
/// its size when shaped, and would cut off a panel that grows.
///
/// While the desktop app shows anything, it raises its windows again, as
/// `RaisedWindows` says.
pub(crate) struct ManagedWindows {
    connection: RustConnection,
    root: Window,
    wm_state: Atom,
    net_client_list: Atom,
    net_wm_pid: Atom,
    net_supporting_wm_check: Atom,
    net_wm_name: Atom,
    utf8_string: Atom,
    net_wm_state: Atom,
    net_wm_state_above: Atom,
    /// Until when to look whether the window manager manages the overlay;
    /// `None` once it does, or once that time has passed.
    looking_until: Option<Instant>,
    /// The windows that the window manager lists, whose process was already
    /// looked up, and which were shaped if they are the desktop app's.
    looked_up_windows: HashSet<Window>,
    /// The windows of the desktop app that the window manager lists.
    desktop_app_windows: HashSet<Window>,
    raised_windows: RaisedWindows,
}

impl ManagedWindows {
    pub(crate) fn connect() -> Result<ManagedWindows, String> {
        let (connection, screen_number) = x11rb::connect(None).map_err(describe)?;
        let root = connection.setup().roots[screen_number].root;
        let intern = |name: &[u8]| -> Result<Atom, String> {
            Ok(connection.intern_atom(false, name).map_err(describe)?.reply().map_err(describe)?.atom)
        };
        let (wm_state, net_client_list, net_wm_pid) =
            (intern(b"WM_STATE")?, intern(b"_NET_CLIENT_LIST")?, intern(b"_NET_WM_PID")?);
        let (net_supporting_wm_check, net_wm_name, utf8_string) =
            (intern(b"_NET_SUPPORTING_WM_CHECK")?, intern(b"_NET_WM_NAME")?, intern(b"UTF8_STRING")?);
        let (net_wm_state, net_wm_state_above) = (intern(b"_NET_WM_STATE")?, intern(b"_NET_WM_STATE_ABOVE")?);
        Ok(ManagedWindows {
            root,
            wm_state,
            net_client_list,
            net_wm_pid,
            net_supporting_wm_check,
            net_wm_name,
            utf8_string,
            net_wm_state,
            net_wm_state_above,
            looking_until: Some(Instant::now() + MANAGEMENT_WAIT),
            looked_up_windows: HashSet::new(),
            desktop_app_windows: HashSet::new(),
            raised_windows: RaisedWindows::new(),
            connection,
        })
    }

    /// At every frame: asks again, once the window manager manages the
    /// overlay of `frame`, to keep it above, and to let through clicks unless
    /// it `catches_clicks`, looking again a little later until then, for at
    /// most `MANAGEMENT_WAIT`; under Xfwm4, shapes the windows that it lists
    /// anew; and raises them while the desktop app `shows_anything`.
    pub(crate) fn ask_window_manager(
        &mut self,
        context: &Context,
        frame: &eframe::Frame,
        (catches_clicks, shows_anything): (bool, bool),
    ) {
        if let Err(problem) = self.adjust_listed_windows() {
            eprintln!("cyrano: the windows that the window manager lists are unknown: {problem}");
        }
        // The overlay, which the panel stays above, is raised first.
        let overlay_window = overlay_window(frame).ok();
        let mut desktop_app_windows: Vec<Window> =
            overlay_window.into_iter().filter(|window| self.desktop_app_windows.contains(window)).collect();
        desktop_app_windows.extend(self.desktop_app_windows.iter().filter(|&&window| Some(window) != overlay_window));
        if let Err(problem) =
            self.raised_windows.raise_while_showing(&self.connection, &desktop_app_windows, shows_anything, context)
        {
            eprintln!("cyrano: the windows could not be raised: {problem}");
        }
        let Some(looking_until) = self.looking_until else {
            return;
        };
        match self.is_managed(frame) {
            Ok(true) => {
                context.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
                context.send_viewport_cmd(ViewportCommand::MousePassthrough(!catches_clicks));
                self.looking_until = None;
            }
            Ok(false) if Instant::now() < looking_until => context.request_repaint_after(MANAGEMENT_POLL_INTERVAL),
            Ok(false) => self.looking_until = None,
            Err(problem) => {
                eprintln!("cyrano: whether the window manager manages the overlay is unknown: {problem}");
                self.looking_until = None;
            }
        }
    }

    fn is_managed(&self, frame: &eframe::Frame) -> Result<bool, String> {
        let overlay_window = overlay_window(frame)?;
        let wm_state = self
            .connection
            .get_property(false, overlay_window, self.wm_state, AtomEnum::ANY, 0, 0)
            .map_err(describe)?
            .reply()
            .map_err(describe)?;
        Ok(wm_state.type_ != u32::from(AtomEnum::NONE))
    }

    /// Asks the window manager again to keep above each window of the desktop
    /// app that it lists, managed, and that was not looked up yet, and shapes
    /// it under Xfwm4: the panel's window is new each time the panel shows,
    /// and winit asks to keep it above before it is managed, which Xfwm4
    /// ignores, as it does for the overlay. Without a window manager, the
    /// list is empty.
    fn adjust_listed_windows(&mut self) -> Result<(), String> {
        let listed_windows: Vec<Window> = self
            .connection
            .get_property(false, self.root, self.net_client_list, AtomEnum::WINDOW, 0, u32::MAX)
            .map_err(describe)?
            .reply()
            .map_err(describe)?
            .value32()
            .map(Iterator::collect)
            .unwrap_or_default();
        self.looked_up_windows.retain(|window| listed_windows.contains(window));
        self.desktop_app_windows.retain(|window| listed_windows.contains(window));
        for window in listed_windows {
            if !self.looked_up_windows.insert(window) || !self.is_of_this_process(window)? {
                continue;
            }
            self.desktop_app_windows.insert(window);
            self.raised_windows.raise_soon();
            self.keep_above(window)?;
            if self.is_under_xfwm4()? {
                self.connection
                    .shape_rectangles(SO::SET, SK::BOUNDING, ClipOrdering::UNSORTED, window, 0, 0, &[WHOLE_WINDOW])
                    .map_err(describe)?;
            }
        }
        Ok(())
    }

    /// Asks the window manager to keep `window` above, as winit does for
    /// always on top, by EWMH's message: add, `_NET_WM_STATE_ABOVE`, from an
    /// application.
    fn keep_above(&self, window: Window) -> Result<(), String> {
        let message = ClientMessageEvent::new(32, window, self.net_wm_state, [1, self.net_wm_state_above, 0, 1, 0]);
        self.connection
            .send_event(false, self.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, message)
            .map_err(describe)?;
        self.connection.flush().map_err(describe)
    }

    /// Whether `window` is the desktop app's, by the process ID that winit
    /// gives each of its windows.
    fn is_of_this_process(&self, window: Window) -> Result<bool, String> {
        let process_id = self
            .connection
            .get_property(false, window, self.net_wm_pid, AtomEnum::CARDINAL, 0, 1)
            .map_err(describe)?
            .reply()
            .map_err(describe)?
            .value32()
            .and_then(|mut values| values.next());
        Ok(process_id == Some(std::process::id()))
    }

    /// Whether the window manager is Xfwm4, by the name of its check window.
    /// Asked for each window shaped: at login, the desktop app may start
    /// before the window manager.
    fn is_under_xfwm4(&self) -> Result<bool, String> {
        let check_window = self
            .connection
            .get_property(false, self.root, self.net_supporting_wm_check, AtomEnum::WINDOW, 0, 1)
            .map_err(describe)?
            .reply()
            .map_err(describe)?
            .value32()
            .and_then(|mut values| values.next());
        let Some(check_window) = check_window else {
            return Ok(false);
        };
        let name = self
            .connection
            .get_property(false, check_window, self.net_wm_name, self.utf8_string, 0, 64)
            .map_err(describe)?
            .reply()
            .map_err(describe)?
            .value;
        Ok(name == b"Xfwm4")
    }
}

fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}
