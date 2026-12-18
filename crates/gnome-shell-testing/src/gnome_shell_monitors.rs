//! GNOME Shell's two virtual monitors, which
//! `scripts/gnome-shell-tests/desktop-session.sh` gives it, as the tests lay
//! them out through Mutter's display configuration.

use std::collections::HashMap;

use zbus::{OwnedVariant, Variant};

use crate::{GnomeShell, LayoutMode};

/// The width of the first of the two virtual monitors, in its pixels.
pub const FIRST_MONITOR_WIDTH: i32 = 1920;
/// The height of the first, in its pixels.
pub const FIRST_MONITOR_HEIGHT: i32 = 1200;
/// The width of the second, in its pixels.
pub const SECOND_MONITOR_WIDTH: i32 = 1280;
/// The height of the second, in its pixels.
pub const SECOND_MONITOR_HEIGHT: i32 = 800;

/// A monitor as `GetCurrentState` gives it: its connector, vendor, product
/// and serial, its modes, and its properties.
type CurrentMonitor = (
    (String, String, String, String),
    Vec<(String, i32, i32, f64, f64, Vec<f64>, HashMap<String, OwnedVariant>)>,
    HashMap<String, OwnedVariant>,
);
/// `GetCurrentState`'s serial, monitors, logical monitors and properties.
type CurrentState = (
    u32,
    Vec<CurrentMonitor>,
    Vec<(i32, i32, f64, u32, bool, Vec<(String, String, String, String)>, HashMap<String, OwnedVariant>)>,
    HashMap<String, OwnedVariant>,
);
/// A logical monitor of `ApplyMonitorsConfig`: its position, scale,
/// transform, whether it is primary, and its monitors' connectors and modes.
type LogicalMonitorConfig<'a> = (i32, i32, f64, u32, bool, Vec<(String, String, HashMap<String, Variant<'a>>)>);

impl GnomeShell {
    /// Shows the first monitor alone, primary, at `scale`, with the monitors
    /// laid out in `layout_mode`.
    pub fn show_the_first_monitor_alone(&self, layout_mode: LayoutMode, scale: f64) {
        let current_state = self.current_state();
        let first_monitor = monitor_config(&current_state.1[0]);
        self.apply_monitors_config(current_state.0, layout_mode, vec![(0, 0, scale, 0, true, vec![first_monitor])]);
    }

    /// Shows both monitors at their full size, the second right of the first,
    /// and the first primary.
    pub fn make_the_first_monitor_primary(&self) {
        let current_state = self.current_state();
        let first_monitor = monitor_config(&current_state.1[0]);
        let second_monitor = monitor_config(&current_state.1[1]);
        self.apply_monitors_config(
            current_state.0,
            LayoutMode::Logical,
            vec![
                (0, 0, 1.0, 0, true, vec![first_monitor]),
                (FIRST_MONITOR_WIDTH, 0, 1.0, 0, false, vec![second_monitor]),
            ],
        );
    }

    /// Shows both monitors at their full size, the second right of the first,
    /// and primary.
    pub fn make_the_second_monitor_primary(&self) {
        let current_state = self.current_state();
        let first_monitor = monitor_config(&current_state.1[0]);
        let second_monitor = monitor_config(&current_state.1[1]);
        self.apply_monitors_config(
            current_state.0,
            LayoutMode::Logical,
            vec![
                (0, 0, 1.0, 0, false, vec![first_monitor]),
                (FIRST_MONITOR_WIDTH, 0, 1.0, 0, true, vec![second_monitor]),
            ],
        );
    }

    /// Shows both monitors, the first right of the second, primary, at
    /// `scale`, as a laptop's display beside an external one: in logical
    /// pixels, the first starts at the second's width.
    pub fn make_the_first_monitor_primary_right_of_the_second(&self, scale: f64) {
        let current_state = self.current_state();
        let first_monitor = monitor_config(&current_state.1[0]);
        let second_monitor = monitor_config(&current_state.1[1]);
        self.apply_monitors_config(
            current_state.0,
            LayoutMode::Logical,
            vec![
                (SECOND_MONITOR_WIDTH, 0, scale, 0, true, vec![first_monitor]),
                (0, 0, 1.0, 0, false, vec![second_monitor]),
            ],
        );
    }

    fn current_state(&self) -> CurrentState {
        zbus::block_on(self.connection().call_method(
            Some("org.gnome.Mutter.DisplayConfig"),
            "/org/gnome/Mutter/DisplayConfig",
            Some("org.gnome.Mutter.DisplayConfig"),
            "GetCurrentState",
            &(),
        ))
        .unwrap()
        .body()
        .deserialize()
        .unwrap()
    }

    /// Applies `logical_monitors` until GNOME Shell restarts, the method that
    /// Settings uses before the user keeps a change, and checks that GNOME
    /// Shell has taken it: a test of a scale that was not applied would pass
    /// for the wrong reason.
    fn apply_monitors_config(&self, serial: u32, layout_mode: LayoutMode, logical_monitors: Vec<LogicalMonitorConfig>) {
        const TEMPORARY_METHOD: u32 = 1;
        let properties = HashMap::from([("layout-mode", Variant::from(layout_mode as u32))]);
        let primary_logical_monitor = logical_monitors.iter().find(|logical_monitor| logical_monitor.4).unwrap();
        let (primary_x, primary_scale) = (primary_logical_monitor.0, primary_logical_monitor.2);
        zbus::block_on(self.connection().call_method(
            Some("org.gnome.Mutter.DisplayConfig"),
            "/org/gnome/Mutter/DisplayConfig",
            Some("org.gnome.Mutter.DisplayConfig"),
            "ApplyMonitorsConfig",
            &(serial, TEMPORARY_METHOD, logical_monitors, properties),
        ))
        .unwrap();
        // GNOME Shell rebuilds its views of the monitors in its main loop,
        // which answers once it has.
        let applied_scale = self.eval("global.display.get_monitor_scale(global.display.get_primary_monitor())");
        assert_eq!(applied_scale, primary_scale.to_string(), "GNOME Shell did not apply the primary monitor's scale");
        let applied_primary_x =
            self.eval("global.display.get_monitor_geometry(global.display.get_primary_monitor()).x");
        assert_eq!(applied_primary_x, primary_x.to_string(), "GNOME Shell did not make the primary monitor primary");
        let current_state = self.current_state();
        assert_eq!(
            current_state.3["layout-mode"].downcast_ref::<u32>(),
            Ok(layout_mode as u32),
            "GNOME Shell did not apply the monitors' layout"
        );
    }
}

/// `monitor` in its preferred mode, the only one of a virtual monitor.
fn monitor_config<'a>(monitor: &CurrentMonitor) -> (String, String, HashMap<String, Variant<'a>>) {
    let ((connector, ..), modes, _) = monitor;
    let preferred_mode = modes
        .iter()
        .find(|mode| mode.6.get("is-preferred").is_some_and(|preferred| preferred.downcast_ref::<bool>() == Ok(true)))
        .unwrap();
    (connector.clone(), preferred_mode.0.clone(), HashMap::new())
}
