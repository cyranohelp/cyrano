use cyrano_ai_support_session::{PixelPoint, PointerObserver, PointerSnapshot, RequirementError};
use x11rb::connection::Connection;
use x11rb::protocol::randr::{ConnectionExt as _, MonitorInfo};
use x11rb::protocol::xproto::{ConnectionExt as _, KeyButMask, Window};
use x11rb::rust_connection::RustConnection;

/// Reads the global pointer position and its buttons' states from the X
/// server. X11 coordinates are pixels of the root window, which spans
/// every monitor: the pointer's are measured from the primary display's
/// top-left corner, like the screenshot's. On an X server the core
/// protocol's state of the buttons is the same for every client, whichever
/// window is under the pointer or holds a grab. Through XWayland it is not:
/// over a Wayland window the buttons read up, without an error, which is why
/// the entrypoint chooses this observer only on X11.
pub struct X11rbPointerObserver {
    connection: RustConnection,
    root: Window,
}

impl X11rbPointerObserver {
    pub fn connect() -> Result<Self, RequirementError> {
        let (connection, screen_number) = x11rb::connect(None).map_err(describe)?;
        let root = connection.setup().roots[screen_number].root;
        Ok(X11rbPointerObserver { connection, root })
    }
}

impl PointerObserver for X11rbPointerObserver {
    fn pointer(&self) -> Result<PointerSnapshot, RequirementError> {
        let reply = self.connection.query_pointer(self.root).map_err(describe)?.reply().map_err(describe)?;
        // Read at every call: the user may rearrange the monitors while the
        // desktop app runs.
        let monitors =
            self.connection.randr_get_monitors(self.root, true).map_err(describe)?.reply().map_err(describe)?.monitors;
        let (origin_x, origin_y) = primary_display_origin(&monitors);
        Ok(PointerSnapshot {
            position: PixelPoint {
                x: f64::from(reply.root_x) - f64::from(origin_x),
                y: f64::from(reply.root_y) - f64::from(origin_y),
            },
            primary_button_down: reply.mask.contains(KeyButMask::BUTTON1),
            other_button_down: other_button_down(reply.mask),
            // X11 keeps no press counts.
            press_counts: None,
        })
    }
}

/// Whether `mask` holds the middle or the right button, beside the primary
/// one, button 1. X11 gives buttons 4 and 5 to the scroll wheel, which is no
/// click, and the core protocol's mask has no bit for the buttons beyond.
fn other_button_down(mask: KeyButMask) -> bool {
    mask.intersects(KeyButMask::BUTTON2 | KeyButMask::BUTTON3)
}

/// The primary display's top-left corner in the root window: the monitor with
/// outputs that RandR marks primary, or else the first, as the screen
/// capturer chooses the monitor it captures.
fn primary_display_origin(monitors: &[MonitorInfo]) -> (i16, i16) {
    let monitors_with_outputs = || monitors.iter().filter(|monitor| !monitor.outputs.is_empty());
    monitors_with_outputs()
        .find(|monitor| monitor.primary)
        .or_else(|| monitors_with_outputs().next())
        .map_or((0, 0), |monitor| (monitor.x, monitor.y))
}

fn describe(error: impl std::fmt::Display) -> RequirementError {
    RequirementError::new(format!("X11 pointer: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_right_button_is_another_button_down() {
        // Exercise and verify
        assert!(other_button_down(KeyButMask::BUTTON3));
    }

    #[test]
    fn a_held_middle_button_is_another_button_down() {
        // Exercise and verify
        assert!(other_button_down(KeyButMask::BUTTON2));
    }

    #[test]
    fn a_held_primary_button_is_not_another_button_down() {
        // Exercise and verify
        assert!(!other_button_down(KeyButMask::BUTTON1));
    }

    #[test]
    fn a_turn_of_the_scroll_wheel_is_not_another_button_down() {
        // Exercise and verify
        assert!(!other_button_down(KeyButMask::BUTTON4 | KeyButMask::BUTTON5));
    }

    #[test]
    fn a_held_key_is_not_another_button_down() {
        // Exercise and verify
        assert!(!other_button_down(KeyButMask::SHIFT | KeyButMask::CONTROL));
    }

    #[test]
    fn the_origin_is_the_corner_of_the_monitor_marked_primary() {
        // Exercise
        let origin = primary_display_origin(&[
            MonitorInfo { x: 0, y: 0, outputs: vec![1], ..MonitorInfo::default() },
            MonitorInfo { primary: true, x: 1920, y: 200, outputs: vec![2], ..MonitorInfo::default() },
        ]);

        // Verify
        assert_eq!(origin, (1920, 200));
    }

    #[test]
    fn without_a_monitor_marked_primary_the_origin_is_the_corner_of_the_first() {
        // Exercise
        let origin = primary_display_origin(&[
            MonitorInfo { x: 1920, y: 0, outputs: vec![1], ..MonitorInfo::default() },
            MonitorInfo { x: 0, y: 0, outputs: vec![2], ..MonitorInfo::default() },
        ]);

        // Verify
        assert_eq!(origin, (1920, 0));
    }

    #[test]
    fn a_monitor_without_outputs_is_never_the_primary_one() {
        // Exercise
        let origin = primary_display_origin(&[
            MonitorInfo { primary: true, x: 1920, y: 0, outputs: vec![], ..MonitorInfo::default() },
            MonitorInfo { x: 0, y: 0, outputs: vec![2], ..MonitorInfo::default() },
        ]);

        // Verify
        assert_eq!(origin, (0, 0));
    }
}
