use std::collections::HashMap;
use std::time::Duration;

use zbus::connection::Builder;
use zbus::{Connection, OwnedVariant};

/// The bus name, object path and interface of Mutter's display
/// configuration, which GNOME's Settings and `gdctl` use, and which answers
/// every application of the desktop session.
pub(crate) const DISPLAY_CONFIG: (&str, &str, &str) =
    ("org.gnome.Mutter.DisplayConfig", "/org/gnome/Mutter/DisplayConfig", "org.gnome.Mutter.DisplayConfig");

/// How long Mutter may take to answer a call on a connection of
/// [`display_config_connection`], which it answers in milliseconds: zbus
/// would otherwise wait forever, and the screen capturer reads the primary
/// display at every capture.
const CALL_TIMEOUT: Duration = Duration::from_secs(5);

/// A display as GNOME's display configuration, Mutter's, says it: under
/// Wayland, XWayland's RandR shows the monitors in the pixels of its own X
/// screen, which differ from the display's own at a fractional scale, and
/// nothing of X11 says the display's own size. Which display is primary comes
/// from RandR, not from here: on GNOME 50, Mutter's display configuration may
/// still flag primary a display that no longer is.
#[derive(Clone, Debug, PartialEq)]
pub struct GnomeDisplay {
    /// The connector of its monitor, such as `eDP-1`, after which XWayland
    /// names the monitor in RandR.
    pub connector: String,
    /// Its top-left corner in GNOME's logical layout, in which the screen
    /// cast portal places the monitor that it shares: in logical pixels,
    /// unless the monitors are laid out in physical ones.
    pub logical_x: i32,
    pub logical_y: i32,
    /// Its size in its own pixels, as its screenshots and the pointer
    /// observer measure it, turned as the display is.
    pub pixel_width: u32,
    pub pixel_height: u32,
    /// Its pixels per logical pixel, as GNOME's Settings shows it.
    pub scale: f64,
}

/// A monitor as `GetCurrentState` gives it: its connector, vendor, product
/// and serial, its modes, and its properties.
type CurrentMonitor = (
    (String, String, String, String),
    Vec<(String, i32, i32, f64, f64, Vec<f64>, HashMap<String, OwnedVariant>)>,
    HashMap<String, OwnedVariant>,
);
/// A logical monitor as `GetCurrentState` gives it: its position, scale,
/// transform, whether it is primary, its monitors and its properties.
type CurrentLogicalMonitor =
    (i32, i32, f64, u32, bool, Vec<(String, String, String, String)>, HashMap<String, OwnedVariant>);
/// `GetCurrentState`'s serial, monitors, logical monitors and properties.
type CurrentState = (u32, Vec<CurrentMonitor>, Vec<CurrentLogicalMonitor>, HashMap<String, OwnedVariant>);

impl GnomeDisplay {
    /// The display of `connector` now, through the session bus.
    pub fn read(connector: &str) -> Result<GnomeDisplay, String> {
        GnomeDisplay::read_all(&display_config_connection().map_err(describe)?)?
            .into_iter()
            .find(|gnome_display| gnome_display.connector == connector)
            .ok_or_else(|| format!("GNOME's displays: GNOME shows no display on {connector}"))
    }

    /// Every display that GNOME shows now.
    pub(crate) fn read_all(connection: &Connection) -> Result<Vec<GnomeDisplay>, String> {
        let (bus_name, object_path, interface) = DISPLAY_CONFIG;
        let current_state: CurrentState = zbus::block_on(connection.call_method(
            Some(bus_name),
            object_path,
            Some(interface),
            "GetCurrentState",
            &(),
        ))
        .map_err(describe)?
        .body()
        .deserialize()
        .map_err(describe)?;
        displays_of(&current_state.1, &current_state.2)
    }
}

/// The monitor of each logical monitor, in its current mode, with the logical
/// monitor's scale and transform. A logical monitor that mirrors several
/// monitors shows each of them.
fn displays_of(
    monitors: &[CurrentMonitor],
    logical_monitors: &[CurrentLogicalMonitor],
) -> Result<Vec<GnomeDisplay>, String> {
    let mut gnome_displays = Vec::new();
    for (logical_x, logical_y, scale, transform, _, logical_monitor_monitors, _) in logical_monitors {
        for (connector, ..) in logical_monitor_monitors {
            let ((_, _, _, _), modes, _) = monitors
                .iter()
                .find(|monitor| &monitor.0.0 == connector)
                .ok_or_else(|| format!("GNOME lists no monitor {connector}"))?;
            let (_, mode_width, mode_height, ..) = modes
                .iter()
                .find(|mode| mode.6.get("is-current").is_some_and(|current| current.downcast_ref::<bool>() == Ok(true)))
                .ok_or_else(|| format!("the monitor {connector} has no current mode"))?;
            // Transforms 1, 3, 5 and 7 turn the display by a quarter: its
            // pixels are then as wide as its mode is high.
            let (pixel_width, pixel_height) =
                if transform % 2 == 1 { (*mode_height, *mode_width) } else { (*mode_width, *mode_height) };
            gnome_displays.push(GnomeDisplay {
                connector: connector.clone(),
                logical_x: *logical_x,
                logical_y: *logical_y,
                pixel_width: u32::try_from(pixel_width).map_err(describe)?,
                pixel_height: u32::try_from(pixel_height).map_err(describe)?,
                scale: *scale,
            });
        }
    }
    Ok(gnome_displays)
}

/// A connection to the session bus on which every call, to Mutter's display
/// configuration or to the bus itself, waits at most [`CALL_TIMEOUT`].
pub(crate) fn display_config_connection() -> zbus::Result<Connection> {
    zbus::block_on(Builder::session().method_timeout(CALL_TIMEOUT).build())
}

fn describe(error: impl std::fmt::Display) -> String {
    format!("GNOME's displays: {error}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A monitor of `connector` with `modes`, each a width, a height and
    /// whether it is the current one, in `GetCurrentState`'s shape.
    fn monitor(connector: &str, modes: &[(i32, i32, bool)]) -> CurrentMonitor {
        let modes = modes
            .iter()
            .map(|&(width, height, current)| {
                let properties = HashMap::from([("is-current".to_string(), OwnedVariant::from(current))]);
                (format!("{width}x{height}"), width, height, 60.0, 1.0, vec![1.0], properties)
            })
            .collect();
        ((connector.to_string(), String::new(), String::new(), String::new()), modes, HashMap::new())
    }

    /// A logical monitor of `connector` at `position` and `scale`, turned by
    /// `transform`, in `GetCurrentState`'s shape.
    fn logical_monitor(
        connector: &str,
        position: (i32, i32),
        scale: f64,
        transform: u32,
        primary: bool,
    ) -> CurrentLogicalMonitor {
        let monitor_specification = (connector.to_string(), String::new(), String::new(), String::new());
        (position.0, position.1, scale, transform, primary, vec![monitor_specification], HashMap::new())
    }

    #[test]
    fn each_display_is_its_monitor_in_its_current_mode_at_its_logical_monitors_scale() {
        // Exercise
        let gnome_displays = displays_of(
            &[monitor("eDP-1", &[(2880, 1800, true)]), monitor("HDMI-1", &[(3840, 2160, false), (1920, 1080, true)])],
            &[logical_monitor("eDP-1", (0, 0), 1.5, 0, false), logical_monitor("HDMI-1", (1920, 0), 1.0, 0, true)],
        );

        // Verify
        assert_eq!(
            gnome_displays,
            Ok(vec![
                GnomeDisplay {
                    connector: "eDP-1".to_string(),
                    logical_x: 0,
                    logical_y: 0,
                    pixel_width: 2880,
                    pixel_height: 1800,
                    scale: 1.5
                },
                GnomeDisplay {
                    connector: "HDMI-1".to_string(),
                    logical_x: 1920,
                    logical_y: 0,
                    pixel_width: 1920,
                    pixel_height: 1080,
                    scale: 1.0
                },
            ])
        );
    }

    #[test]
    fn a_display_turned_by_a_quarter_is_as_wide_as_its_mode_is_high() {
        // Exercise
        let gnome_displays =
            displays_of(&[monitor("eDP-1", &[(2880, 1800, true)])], &[logical_monitor("eDP-1", (0, 0), 2.0, 1, true)]);

        // Verify
        assert_eq!(
            gnome_displays,
            Ok(vec![GnomeDisplay {
                connector: "eDP-1".to_string(),
                logical_x: 0,
                logical_y: 0,
                pixel_width: 1800,
                pixel_height: 2880,
                scale: 2.0
            }])
        );
    }

    #[test]
    fn a_monitor_without_a_current_mode_is_an_error() {
        // Exercise
        let gnome_displays =
            displays_of(&[monitor("eDP-1", &[(2880, 1800, false)])], &[logical_monitor("eDP-1", (0, 0), 1.0, 0, true)]);

        // Verify
        assert!(gnome_displays.is_err());
    }
}
