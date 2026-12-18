use eframe::egui::IconData;

/// The 256-pixel render of `assets/cyrano-icon.svg`. One size is enough: on
/// macOS it becomes the Dock icon, on X11 the window's `_NET_WM_ICON`, and both
/// scale it to the size they show.
const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/cyrano-icon-256.png");

/// The application icon of every window: the logo on the ink's rounded square.
/// It decodes the PNG, so call it once, when a window opens.
pub fn app_icon() -> IconData {
    // The PNG is embedded at build time, and the tests decode it.
    eframe::icon_data::from_png_bytes(APP_ICON_PNG).expect("the embedded app icon is a valid PNG")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_icon_decodes_to_a_square_with_transparent_corners_and_an_opaque_centre() {
        // Exercise
        let icon_data = app_icon();

        // Verify
        let alpha_at = |x: u32, y: u32| icon_data.rgba[((y * icon_data.width + x) * 4 + 3) as usize];
        assert_eq!((icon_data.width, icon_data.height), (256, 256));
        assert_eq!(alpha_at(0, 0), 0);
        assert_eq!(alpha_at(128, 128), 255);
    }
}
