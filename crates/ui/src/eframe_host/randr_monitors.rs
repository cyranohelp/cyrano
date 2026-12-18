use eframe::egui::{Rect, pos2, vec2};
use x11rb::connection::Connection;
use x11rb::protocol::randr::{ConnectionExt as _, MonitorInfo};
use x11rb::protocol::xproto::{Atom, ConnectionExt as _, Window};
use x11rb::rust_connection::RustConnection;

/// The X server's monitors, through RandR. The root window spans them all,
/// and the screenshot covers only the primary display, RandR's primary
/// monitor, wherever it is. Under Wayland, XWayland's RandR names each
/// monitor after its connector, and marks primary the one that Mutter tells
/// it; on GNOME 50, Mutter's display configuration may still flag primary
/// one that is no longer, while RandR's primary is right.
pub(crate) struct RandrMonitors {
    connection: RustConnection,
    root: Window,
    /// The last monitor's name looked up, as an atom and as text.
    named_monitor: Option<(Atom, String)>,
}

/// The primary display's monitor: its rectangle in the root window's
/// pixels, and its name, its connector under XWayland.
pub(crate) struct PrimaryMonitor {
    pub(crate) rect: Rect,
    pub(crate) name: String,
}

impl RandrMonitors {
    pub(crate) fn connect() -> Result<RandrMonitors, String> {
        let (connection, screen_number) = x11rb::connect(None).map_err(describe)?;
        let root = connection.setup().roots[screen_number].root;
        Ok(RandrMonitors { connection, root, named_monitor: None })
    }

    /// The primary display's monitor, read now: the user may rearrange the
    /// monitors while the desktop app runs.
    pub(crate) fn primary_monitor(&mut self) -> Result<PrimaryMonitor, String> {
        let monitors =
            self.connection.randr_get_monitors(self.root, true).map_err(describe)?.reply().map_err(describe)?.monitors;
        let monitor = primary_display_monitor(&monitors).ok_or_else(|| "RandR lists no monitor".to_string())?;
        let rect = Rect::from_min_size(
            pos2(f32::from(monitor.x), f32::from(monitor.y)),
            vec2(f32::from(monitor.width), f32::from(monitor.height)),
        );
        Ok(PrimaryMonitor { rect, name: self.name_of(monitor.name)? })
    }

    /// The text of the atom `name`, asked once for each monitor's name.
    fn name_of(&mut self, name: Atom) -> Result<String, String> {
        if let Some((named_atom, text)) = &self.named_monitor
            && *named_atom == name
        {
            return Ok(text.clone());
        }
        let text = String::from_utf8_lossy(
            &self.connection.get_atom_name(name).map_err(describe)?.reply().map_err(describe)?.name,
        )
        .into_owned();
        self.named_monitor = Some((name, text.clone()));
        Ok(text)
    }
}

/// The primary display's monitor: the one with outputs that RandR marks
/// primary, or else the first, as the screen capturer chooses the monitor it
/// captures.
fn primary_display_monitor(monitors: &[MonitorInfo]) -> Option<&MonitorInfo> {
    let monitors_with_outputs = || monitors.iter().filter(|monitor| !monitor.outputs.is_empty());
    monitors_with_outputs().find(|monitor| monitor.primary).or_else(|| monitors_with_outputs().next())
}

fn describe(error: impl std::fmt::Display) -> String {
    format!("X11 monitors: {error}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_primary_display_is_the_monitor_marked_primary() {
        // Exercise
        let primary_display_x = primary_display_monitor(&[
            MonitorInfo { x: 0, outputs: vec![1], ..MonitorInfo::default() },
            MonitorInfo { primary: true, x: 1920, outputs: vec![2], ..MonitorInfo::default() },
        ])
        .map(|monitor| monitor.x);

        // Verify
        assert_eq!(primary_display_x, Some(1920));
    }

    #[test]
    fn without_a_monitor_marked_primary_the_primary_display_is_the_first() {
        // Exercise
        let primary_display_x = primary_display_monitor(&[
            MonitorInfo { x: 1920, outputs: vec![1], ..MonitorInfo::default() },
            MonitorInfo { x: 0, outputs: vec![2], ..MonitorInfo::default() },
        ])
        .map(|monitor| monitor.x);

        // Verify
        assert_eq!(primary_display_x, Some(1920));
    }

    #[test]
    fn a_monitor_without_outputs_is_never_the_primary_display() {
        // Exercise
        let primary_display_x = primary_display_monitor(&[
            MonitorInfo { primary: true, x: 1920, outputs: vec![], ..MonitorInfo::default() },
            MonitorInfo { x: 0, outputs: vec![2], ..MonitorInfo::default() },
        ])
        .map(|monitor| monitor.x);

        // Verify
        assert_eq!(primary_display_x, Some(0));
    }
}
