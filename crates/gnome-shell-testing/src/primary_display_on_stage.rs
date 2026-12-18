use crate::GnomeShell;

/// Where GNOME Shell's primary display is on its stage, which the pointer
/// moves on, and how many of the display's own pixels one unit of the stage
/// spans: the display's scale where the monitors are laid out in logical
/// pixels, one in physical ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimaryDisplayOnStage {
    pub x: f64,
    pub y: f64,
    pub pixels_per_stage_unit: f64,
}

impl PrimaryDisplayOnStage {
    /// The point of the stage at `(x, y)` of the display's own pixels.
    pub fn stage_point(&self, x: f64, y: f64) -> (i32, i32) {
        (
            (self.x + x / self.pixels_per_stage_unit).round() as i32,
            (self.y + y / self.pixels_per_stage_unit).round() as i32,
        )
    }

    /// The pixel of a screenshot of the whole stage, `screenshot_width`
    /// pixels wide, at `(x, y)` of the display's own pixels. GNOME Shell
    /// takes it at the largest scale of the monitors.
    pub fn screenshot_point(&self, gnome_shell: &GnomeShell, screenshot_width: u32, x: f64, y: f64) -> (u32, u32) {
        let stage_width: f64 = gnome_shell.eval("global.stage.width").parse().unwrap();
        let pixels_per_stage_unit = f64::from(screenshot_width) / stage_width;
        (
            ((self.x + x / self.pixels_per_stage_unit) * pixels_per_stage_unit).round() as u32,
            ((self.y + y / self.pixels_per_stage_unit) * pixels_per_stage_unit).round() as u32,
        )
    }
}

impl GnomeShell {
    /// Where the primary display is on the stage now. The stage's view of
    /// the display knows its pixels per unit of the stage.
    pub fn primary_display_on_stage(&self) -> PrimaryDisplayOnStage {
        let placement = self.eval(
            "const Mtk = imports.gi.Mtk;
             const monitor = global.display.get_monitor_geometry(global.display.get_primary_monitor());
             const layout = new Mtk.Rectangle();
             const view = global.stage.peek_stage_views().find(view => {
                 view.get_layout(layout); return layout.x === monitor.x && layout.y === monitor.y; });
             [monitor.x, monitor.y, view.get_scale()].join(' ')",
        );
        let numbers: Vec<f64> = placement.trim_matches('"').split(' ').map(|number| number.parse().unwrap()).collect();
        PrimaryDisplayOnStage { x: numbers[0], y: numbers[1], pixels_per_stage_unit: numbers[2] }
    }
}
