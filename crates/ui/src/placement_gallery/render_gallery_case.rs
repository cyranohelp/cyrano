use image::RgbaImage;

use crate::offscreen::render_scene;
use crate::placement_gallery::GalleryCase;
use crate::placement_gallery::paint_made_up_screen::paint_made_up_screen;

/// The gallery's images have a pixel per point, as the screenshot does.
const PIXELS_PER_POINT: f32 = 1.0;

/// The image of `gallery_case`: its made-up screen with the overlay and the
/// panel that the desktop app's own scene paints over it, once they have
/// settled.
pub(crate) fn render_gallery_case(gallery_case: &GalleryCase) -> RgbaImage {
    render_scene(
        gallery_case.screen_size,
        PIXELS_PER_POINT,
        gallery_case.state.clone(),
        gallery_case.language,
        paint_made_up_screen,
    )
}
