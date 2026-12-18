use std::num::NonZeroUsize;
use std::ops::Range;
use std::sync::{Mutex, PoisonError};
use std::thread;

use eframe::egui::{Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2};

use crate::overlay::backdrop_distance::{BackdropDistance, SMOOTH_UNION_OUTSET};
use crate::overlay::backdrop_shape::BackdropShape;
use crate::overlay::mascot_distance_field::MascotDistanceField;
use crate::placement::Staging;
use crate::theme::LOOKING_DIMMING;

/// How far beyond the panel and the mascot the backdrop fades away, in
/// points.
pub(crate) const FADE_WIDTH: f32 = 28.0;
/// How dark the backdrop is at their edge, as a share of the looking
/// dimming: enough to set them apart, not a halo.
const BACKDROP_STRENGTH: f32 = 0.6;
/// A texel per point, on any display: the darkness changes smoothly over
/// `FADE_WIDTH`, and the panel and the mascot cover where it starts to fall,
/// so that the texture's linear interpolation shows it as a texel per pixel
/// would, at a quarter of the texels on a Retina display.
const TEXELS_PER_POINT: f32 = 1.0;
/// The most texels the backdrop's texture has. A texel takes about 30 ns to
/// make, and the texture is made again in every frame while the panel and the
/// mascot move: a panel of 500 by 340 points with its pills and the mascot
/// perched on it takes 400 thousand texels, some 12 ms of one core, 3 ms over
/// the four cores of a modest laptop. Within 1.6 million, the backdrop stays
/// as fine while the mascot walks far from the panel, and softens beyond.
const MAX_BACKDROP_TEXELS: f32 = 1_600_000.0;

/// A dark shadow behind the panel, its pills, its tail and the mascot, in
/// the tone of the looking dimming. It follows their outer contour as one
/// shape, around the mascot's head an oval, as dark within it and on
/// it, and fades away within `FADE_WIDTH` beyond it, so that it sets them
/// apart from the screen and leaves the rest as it is.
///
/// Its darkness is a texture at the display's resolution, made again only
/// when the shape or the pixels per point change: the panel and the mascot
/// stand still in most frames.
pub(crate) struct Backdrop {
    mascot_distance_field: MascotDistanceField,
    /// `None` until the backdrop first shows.
    backdrop_texture: Option<BackdropTexture>,
}

/// The backdrop's darkness for one shape, as a white mask whose alpha is the
/// darkness, which the tone tints.
struct BackdropTexture {
    backdrop_shape: BackdropShape,
    pixels_per_point: f32,
    texture: TextureHandle,
    /// Where the texture goes on the overlay, on whole texels.
    rect: Rect,
}

impl Backdrop {
    pub(crate) fn new() -> Backdrop {
        Backdrop { mascot_distance_field: MascotDistanceField::load(), backdrop_texture: None }
    }

    /// Paints the backdrop behind the panel and the mascot as `staging`
    /// places them, and the panel's pills at `pill_rects`; `opacity` fades it
    /// in and out.
    pub(crate) fn paint(&mut self, painter: &Painter, staging: &Staging, pill_rects: Vec<Rect>, opacity: f32) {
        if opacity <= 0.0 {
            return;
        }
        let backdrop_shape = BackdropShape::of(staging, pill_rects);
        let pixels_per_point = painter.pixels_per_point();
        let up_to_date = self.backdrop_texture.as_ref().is_some_and(|backdrop_texture| {
            backdrop_texture.backdrop_shape == backdrop_shape && backdrop_texture.pixels_per_point == pixels_per_point
        });
        if !up_to_date {
            let max_texture_side = painter.ctx().input(|input| input.max_texture_side);
            let (image, rect) = self.rasterize(&backdrop_shape, pixels_per_point, max_texture_side);
            match &mut self.backdrop_texture {
                Some(backdrop_texture) => {
                    backdrop_texture.texture.set(image, TextureOptions::LINEAR);
                    backdrop_texture.backdrop_shape = backdrop_shape;
                    backdrop_texture.pixels_per_point = pixels_per_point;
                    backdrop_texture.rect = rect;
                }
                None => {
                    let texture = painter.ctx().load_texture("backdrop", image, TextureOptions::LINEAR);
                    self.backdrop_texture = Some(BackdropTexture { backdrop_shape, pixels_per_point, texture, rect });
                }
            }
        }
        if let Some(backdrop_texture) = &self.backdrop_texture {
            let tint = LOOKING_DIMMING.gamma_multiply(BACKDROP_STRENGTH * opacity);
            let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(backdrop_texture.texture.id(), backdrop_texture.rect, whole_texture, tint);
        }
    }

    /// The darkness around `backdrop_shape`, `TEXELS_PER_POINT` but no more
    /// than a texel per pixel, or fewer within `MAX_BACKDROP_TEXELS`, over the
    /// shape's bounds and the fade around them, and where it goes on the
    /// overlay.
    fn rasterize(
        &self,
        backdrop_shape: &BackdropShape,
        pixels_per_point: f32,
        max_texture_side: usize,
    ) -> (ColorImage, Rect) {
        let area = backdrop_shape.bounds().expand(FADE_WIDTH + SMOOTH_UNION_OUTSET);
        // egui refuses a texture larger than the graphics card takes, and a
        // large one takes long to make. The backdrop is soft: fewer texels
        // then do.
        let texels_per_point = TEXELS_PER_POINT
            .min(pixels_per_point)
            .min((max_texture_side - 2) as f32 / area.width().max(area.height()))
            .min(texels_per_point_within(area.size(), MAX_BACKDROP_TEXELS));
        let texel_min = (area.min.to_vec2() * texels_per_point).floor();
        let texel_max = (area.max.to_vec2() * texels_per_point).ceil();
        let size = [(texel_max.x - texel_min.x) as usize, (texel_max.y - texel_min.y) as usize];
        let rect =
            Rect::from_min_max((texel_min / texels_per_point).to_pos2(), (texel_max / texels_per_point).to_pos2());
        let backdrop_distance = BackdropDistance::new(backdrop_shape, &self.mascot_distance_field);
        let reaches = backdrop_distance.reaches();
        let mut pixels = vec![Color32::TRANSPARENT; size[0] * size[1]];
        // While the panel and the mascot move, the texture is made again in
        // every frame: the processor's cores take its rows in turn, so that
        // the faster cores take more of them.
        let rows = Mutex::new(pixels.chunks_mut(size[0]).enumerate());
        let threads = thread::available_parallelism().map_or(1, NonZeroUsize::get);
        thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    loop {
                        // A thread that panics while it holds the lock
                        // panics the whole scope anyway.
                        let next_row = rows.lock().unwrap_or_else(PoisonError::into_inner).next();
                        let Some((row, row_pixels)) = next_row else { break };
                        // The texels beyond every part's reach stay
                        // transparent: while the mascot walks far from the
                        // panel, they are most of the texture.
                        let row_centre = rect.min.y + (row as f32 + 0.5) / texels_per_point;
                        for columns in columns_within_reach(&reaches, row_centre, rect.min.x, texels_per_point, size[0])
                        {
                            for column in columns {
                                let texel_centre =
                                    rect.min + vec2(column as f32 + 0.5, row as f32 + 0.5) / texels_per_point;
                                row_pixels[column] =
                                    Color32::from_white_alpha(darkness(backdrop_distance.distance(texel_centre)));
                            }
                        }
                    }
                });
            }
        });
        (ColorImage::new(size, pixels), rect)
    }
}

/// The texels per point at which an area of `size` points takes `texels`
/// texels, with a texel more on each side for the rounding to whole texels.
fn texels_per_point_within(size: Vec2, texels: f32) -> f32 {
    // (width t + 2)(height t + 2) = texels, solved for t.
    let product = size.x * size.y;
    let sum = size.x + size.y;
    (-sum + (sum * sum + product * (texels - 4.0)).sqrt()) / product
}

/// The columns of a row of `columns` texels, centred at `row_centre`, whose
/// centres lie within one of `reaches`, as ranges in order that do not
/// overlap; the row starts at `left`.
fn columns_within_reach(
    reaches: &[Rect],
    row_centre: f32,
    left: f32,
    texels_per_point: f32,
    columns: usize,
) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = reaches
        .iter()
        .filter(|reach| reach.y_range().contains(row_centre))
        .map(|reach| {
            let first = ((reach.min.x - left) * texels_per_point - 0.5).ceil().max(0.0) as usize;
            let end = (((reach.max.x - left) * texels_per_point - 0.5).floor() + 1.0).max(0.0) as usize;
            first.min(columns)..end.min(columns)
        })
        .collect();
    ranges.sort_by_key(|range| range.start);
    let mut merged_ranges: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match merged_ranges.last_mut() {
            Some(last_range) if range.start <= last_range.end => last_range.end = last_range.end.max(range.end),
            _ => merged_ranges.push(range),
        }
    }
    merged_ranges
}

/// The darkness `distance` points beyond the shape, as an alpha: full on and
/// within it, none at the fade's far edge, softly between.
fn darkness(distance: f32) -> u8 {
    let share = (distance / FADE_WIDTH).clamp(0.0, 1.0);
    let smooth = share * share * (3.0 - 2.0 * share);
    ((1.0 - smooth) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Pos2, RawInput, Rect, vec2};

    use super::*;
    use crate::placement::PanelPlacement;

    /// Paints `backdrop` in one frame of `context`, and returns how many
    /// textures the frame uploads.
    fn paint_frame(context: &Context, backdrop: &mut Backdrop, staging: &Staging, opacity: f32) -> usize {
        let full_output =
            context.run_ui(RawInput::default(), |ui| backdrop.paint(ui.painter(), staging, Vec::new(), opacity));
        let uploaded_texture_count = full_output.textures_delta.set.len();
        full_output.drop_without_applying_deltas();
        uploaded_texture_count
    }

    #[test]
    fn painting_the_same_staging_again_uploads_no_texture() {
        // Setup SUT
        let context = Context::default();
        let mut backdrop = Backdrop::new();
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        paint_frame(&context, &mut backdrop, &staging, 1.0);

        // Exercise
        let uploaded_texture_count = paint_frame(&context, &mut backdrop, &staging, 1.0);

        // Verify
        assert_eq!(uploaded_texture_count, 0);
    }

    #[test]
    fn painting_the_same_staging_at_another_opacity_uploads_no_texture() {
        // Setup SUT
        let context = Context::default();
        let mut backdrop = Backdrop::new();
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );
        paint_frame(&context, &mut backdrop, &staging, 1.0);

        // Exercise
        let uploaded_texture_count = paint_frame(&context, &mut backdrop, &staging, 0.5);

        // Verify
        assert_eq!(uploaded_texture_count, 0);
    }

    #[test]
    fn rasterizing_for_a_dense_display_keeps_within_the_texel_budget() {
        // Setup SUT
        let backdrop = Backdrop::new();
        let staging = Staging::at_rest(
            vec2(500.0, 340.0),
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0)),
            &PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 },
        );

        // Exercise
        let (image, _) = backdrop.rasterize(&BackdropShape::of(&staging, Vec::new()), 4.0, 16384);

        // Verify
        assert!(image.pixels().len() as f32 <= MAX_BACKDROP_TEXELS, "{:?}", image.resolution());
    }

    #[test]
    fn overlapping_reaches_make_one_range_of_columns() {
        // Exercise
        let columns = columns_within_reach(
            &[
                Rect::from_min_max(pos2(30.0, 0.0), pos2(60.0, 10.0)),
                Rect::from_min_max(pos2(10.0, 0.0), pos2(40.0, 10.0)),
            ],
            5.0,
            0.0,
            1.0,
            100,
        );

        // Verify
        assert_eq!(columns, vec![10..60]);
    }

    #[test]
    fn a_reach_above_the_row_covers_none_of_its_columns() {
        // Exercise
        let columns =
            columns_within_reach(&[Rect::from_min_max(pos2(10.0, 0.0), pos2(40.0, 10.0))], 15.0, 0.0, 1.0, 100);

        // Verify
        assert!(columns.is_empty());
    }

    #[test]
    fn painting_a_taller_panel_uploads_the_texture_again() {
        // Setup SUT
        let context = Context::default();
        let mut backdrop = Backdrop::new();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 800.0));
        let panel_placement = PanelPlacement { side_margin: 24.0, top_margin: 24.0, bottom_margin: 64.0 };
        paint_frame(&context, &mut backdrop, &Staging::at_rest(vec2(500.0, 340.0), 0, screen, &panel_placement), 1.0);

        // Exercise
        let taller_staging = Staging::at_rest(vec2(500.0, 380.0), 0, screen, &panel_placement);
        let uploaded_texture_count = paint_frame(&context, &mut backdrop, &taller_staging, 1.0);

        // Verify
        assert_eq!(uploaded_texture_count, 1);
    }
}
