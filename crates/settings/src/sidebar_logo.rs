use eframe::egui::{ColorImage, Context, TextureFilter, TextureHandle, TextureOptions};

/// The logo alone, on a transparent square, placed as in
/// `assets/cyrano-icon-small.svg`, at twice the size it was first drawn, so
/// that it is crisp on a display of two pixels per point.
const SIDEBAR_LOGO_PNG: &[u8] = include_bytes!("../../../assets/cyrano-logo-badge-88.png");

/// The side of the logo's square in the sidebar, in points.
pub(crate) const SIDEBAR_LOGO_SIZE: f32 = 44.0;

/// The logo beside the window's name, as a texture of `context`. It decodes
/// the PNG, so call it once, when the window opens.
pub(crate) fn sidebar_logo(context: &Context) -> TextureHandle {
    // Mipmaps keep it smooth on a display of one pixel per point, where it is
    // drawn smaller than its pixels.
    let texture_options = TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR };
    context.load_texture("sidebar-logo", decode_sidebar_logo(), texture_options)
}

fn decode_sidebar_logo() -> ColorImage {
    // The PNG is embedded at build time, and the tests decode it.
    let decoded_png = eframe::icon_data::from_png_bytes(SIDEBAR_LOGO_PNG).expect("the embedded logo is a valid PNG");
    ColorImage::from_rgba_unmultiplied([decoded_png.width as usize, decoded_png.height as usize], &decoded_png.rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sidebar_logo_has_two_pixels_for_each_point() {
        // Exercise
        let sidebar_logo_image = decode_sidebar_logo();

        // Verify
        let pixels = (SIDEBAR_LOGO_SIZE * 2.0) as usize;
        assert_eq!(sidebar_logo_image.resolution(), [pixels, pixels]);
    }
}
