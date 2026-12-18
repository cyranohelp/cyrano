use eframe::egui::epaint::RectShape;
use eframe::egui::{
    Color32, ColorImage, Context, CornerRadius, Id, Painter, Rect, Stroke, StrokeKind, TextureHandle, TextureOptions,
    pos2,
};

use crate::{RAISED, SURFACE, Typeface, YELLOW};

/// The border of an initial's tile, inside its square, so that the tile
/// shows on a surface row.
const INITIAL_TILE_BORDER_WIDTH: f32 = 2.0;

/// The portrait of a helper, or of the user: their photo, cropped to fill
/// `rect` as the canvas's `object-fit: cover` with `object-position: 50% 25%`
/// does, or the initial of their name, bold and yellow on the surface inside
/// a raised border, without a photo or with one that cannot be decoded. A
/// rounded square, with a radius of a quarter of its side, everywhere, and
/// one of the design system's two sizes.
pub struct Portrait<'a> {
    pub name: &'a str,
    /// A JPEG.
    pub photo: Option<&'a [u8]>,
    pub rect: Rect,
    pub initial_size: f32,
}

impl Portrait<'_> {
    /// The side of a portrait in rows and list choices, and its initial's
    /// size.
    pub const ROW_SIZE: f32 = 52.0;
    pub const ROW_INITIAL_SIZE: f32 = 24.0;
    /// The side of a portrait in Cyrano's window, and its initial's size.
    pub const WINDOW_SIZE: f32 = 64.0;
    pub const WINDOW_INITIAL_SIZE: f32 = 30.0;

    pub fn paint(&self, painter: &Painter) {
        let corner_radius = CornerRadius::same((self.rect.width() / 4.0).round() as u8);
        match self.photo.and_then(|photo| photo_texture(painter.ctx(), self.name, photo)) {
            Some(texture) => {
                let uv = cover_uv(texture.resolution_vec2().x / texture.resolution_vec2().y, self.rect.aspect_ratio());
                painter.add(RectShape::filled(self.rect, corner_radius, Color32::WHITE).with_texture(texture.id(), uv));
            }
            None => {
                painter.rect(
                    self.rect,
                    corner_radius,
                    SURFACE,
                    Stroke::new(INITIAL_TILE_BORDER_WIDTH, RAISED),
                    StrokeKind::Inside,
                );
                let galley = painter.layout_no_wrap(initial(self.name), Typeface::bold(self.initial_size), YELLOW);
                painter.galley(self.rect.center() - galley.size() / 2.0, galley, YELLOW);
            }
        }
    }
}

/// The photo's texture, decoded once per context and kept in its memory;
/// `None` when it cannot be decoded.
fn photo_texture(context: &Context, name: &str, photo: &[u8]) -> Option<TextureHandle> {
    let id = Id::unique(("helper-photo", photo));
    if let Some(photo_texture) = context.data(|data| data.get_temp::<Option<TextureHandle>>(id)) {
        return photo_texture;
    }
    // The helpers file checks only that a photo starts as a JPEG.
    let photo_texture = match image::load_from_memory_with_format(photo, image::ImageFormat::Jpeg) {
        Ok(decoded_photo) => {
            let rgba_photo = decoded_photo.to_rgba8();
            let size = [rgba_photo.width() as usize, rgba_photo.height() as usize];
            let color_image = ColorImage::from_rgba_unmultiplied(size, rgba_photo.as_raw());
            Some(context.load_texture(format!("helper-photo-{id:?}"), color_image, TextureOptions::LINEAR))
        }
        Err(error) => {
            eprintln!("cyrano: the photo of {name}: {error}");
            None
        }
    };
    context.data_mut(|data| data.insert_temp(id, photo_texture.clone()));
    photo_texture
}

/// The first letter of `name`, past any space, in upper case, as the support
/// app shows it.
fn initial(name: &str) -> String {
    name.trim().chars().next().map(|first_character| first_character.to_uppercase().collect()).unwrap_or_default()
}

/// The part of a photo `photo_aspect` wide for each unit of height that fills
/// a frame `frame_aspect` wide, centred across and a quarter of the way down.
fn cover_uv(photo_aspect: f32, frame_aspect: f32) -> Rect {
    if photo_aspect > frame_aspect {
        let width = frame_aspect / photo_aspect;
        Rect::from_min_max(pos2((1.0 - width) / 2.0, 0.0), pos2((1.0 + width) / 2.0, 1.0))
    } else {
        let height = photo_aspect / frame_aspect;
        let top = (1.0 - height) * 0.25;
        Rect::from_min_max(pos2(0.0, top), pos2(1.0, top + height))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tall_photo_in_a_square_keeps_its_upper_part() {
        // Exercise
        let uv = cover_uv(0.5, 1.0);

        // Verify
        assert_eq!(uv, Rect::from_min_max(pos2(0.0, 0.125), pos2(1.0, 0.625)));
    }

    #[test]
    fn a_wide_photo_in_a_square_keeps_its_middle() {
        // Exercise
        let uv = cover_uv(2.0, 1.0);

        // Verify
        assert_eq!(uv, Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0)));
    }

    #[test]
    fn the_initial_of_a_name_with_leading_spaces_and_lower_case_is_its_first_letter_in_upper_case() {
        // Exercise and verify
        assert_eq!(initial("  andrea"), "A");
    }
}
