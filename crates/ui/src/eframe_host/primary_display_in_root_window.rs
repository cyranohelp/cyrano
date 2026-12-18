use eframe::egui::Rect;

use crate::eframe_host::randr_monitors::RandrMonitors;
use crate::eframe_host::watched_gnome_displays::WatchedGnomeDisplays;

/// Where the primary display is in the root window, which the windows are
/// placed in, and how the root window's pixels compare with the display's
/// own, in which its screenshots, its targets and the pointer observer
/// measure it.
///
/// On an X server they are the same. Under Wayland, XWayland's root window
/// is in pixels of its own: on GNOME, at a fractional scale, each logical
/// pixel spans as many of them as the scale rounded up, which Mutter then
/// shrinks to the display's own (2560 of them across a display of 1920 at a
/// scale of 1.5). So the user interface compares the sizes themselves, and
/// assumes no scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PrimaryDisplayInRootWindow {
    /// In the root window's pixels.
    pub(crate) rect: Rect,
    pub(crate) root_pixels_per_display_pixel: f32,
    /// How many of the root window's pixels one of the display's logical
    /// pixels spans: as many as its scale's worth of its own pixels, a whole
    /// number where GNOME lays the monitors out in logical pixels.
    pub(crate) root_pixels_per_logical_pixel: f32,
}

impl PrimaryDisplayInRootWindow {
    /// The primary display now, RandR's primary monitor, in pixels of its
    /// own where `gnome_displays` says none.
    pub(crate) fn find(
        randr_monitors: &mut RandrMonitors,
        gnome_displays: Option<&WatchedGnomeDisplays>,
    ) -> Result<PrimaryDisplayInRootWindow, String> {
        let primary_monitor = randr_monitors.primary_monitor()?;
        let Some(gnome_displays) = gnome_displays else {
            return Ok(PrimaryDisplayInRootWindow {
                rect: primary_monitor.rect,
                root_pixels_per_display_pixel: 1.0,
                root_pixels_per_logical_pixel: 1.0,
            });
        };
        let gnome_display = gnome_displays.display_of(&primary_monitor.name)?;
        let root_pixels_per_display_pixel = primary_monitor.rect.width() / gnome_display.pixel_width as f32;
        Ok(PrimaryDisplayInRootWindow {
            rect: primary_monitor.rect,
            root_pixels_per_display_pixel,
            root_pixels_per_logical_pixel: root_pixels_per_display_pixel * gnome_display.scale as f32,
        })
    }
}
