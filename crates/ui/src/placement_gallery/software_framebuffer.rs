use eframe::egui::{ClippedPrimitive, Color32, Mesh, Pos2, Rect, Vec2, epaint::Primitive, pos2};
use image::RgbaImage;

use crate::placement_gallery::software_textures::{SoftwareTextures, channels};

/// The pixels that egui's tessellated shapes are painted on, without a GPU:
/// each triangle's pixels whose centres it covers take its colours and its
/// texture, interpolated, blended over what is there as egui's renderers
/// blend, in premultiplied alpha and in gamma space. egui's own feathering
/// smooths the edges, as on a display.
pub(crate) struct SoftwareFramebuffer {
    width: usize,
    height: usize,
    /// Premultiplied, from 0 to 1 per channel, row by row.
    pixels: Vec<[f32; 4]>,
}

impl SoftwareFramebuffer {
    /// A transparent framebuffer of `width` by `height` pixels.
    pub(crate) fn new(width: usize, height: usize) -> SoftwareFramebuffer {
        SoftwareFramebuffer { width, height, pixels: vec![[0.0; 4]; width * height] }
    }

    /// Paints `clipped_primitives`, in points of `pixels_per_point` pixels,
    /// with their origin at `origin` pixels of the framebuffer, over what is there.
    pub(crate) fn paint(
        &mut self,
        clipped_primitives: &[ClippedPrimitive],
        software_textures: &SoftwareTextures,
        pixels_per_point: f32,
        origin: Vec2,
    ) {
        let to_framebuffer = |point: Pos2| (point.to_vec2() * pixels_per_point + origin).to_pos2();
        let framebuffer_rect = Rect::from_min_max(Pos2::ZERO, pos2(self.width as f32, self.height as f32));
        for clipped_primitive in clipped_primitives {
            let clip_rect = Rect::from_min_max(
                to_framebuffer(clipped_primitive.clip_rect.min),
                to_framebuffer(clipped_primitive.clip_rect.max),
            )
            .intersect(framebuffer_rect);
            match &clipped_primitive.primitive {
                Primitive::Mesh(mesh) => self.paint_mesh(mesh, software_textures, clip_rect, &to_framebuffer),
                // The desktop app paints no callbacks, and embeds no native
                // views, whose holes egui clears.
                Primitive::Callback(_) | Primitive::Clear(_) => {}
            }
        }
    }

    fn paint_mesh(
        &mut self,
        mesh: &Mesh,
        software_textures: &SoftwareTextures,
        clip_rect: Rect,
        to_framebuffer: &impl Fn(Pos2) -> Pos2,
    ) {
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let vertices = [0, 1, 2].map(|corner| &mesh.vertices[triangle[corner] as usize]);
            let positions = vertices.map(|vertex| to_framebuffer(vertex.pos));
            let colors = vertices.map(|vertex| channels(vertex.color));
            let uvs = vertices.map(|vertex| [vertex.uv.x, vertex.uv.y]);
            let area = edge(positions[0], positions[1], positions[2]);
            if area == 0.0 {
                continue;
            }
            let bounds = Rect::from_points(&positions).intersect(clip_rect);
            if !bounds.is_positive() {
                continue;
            }
            for y in bounds.min.y.floor() as usize..bounds.max.y.ceil() as usize {
                for x in bounds.min.x.floor() as usize..bounds.max.x.ceil() as usize {
                    let centre = pos2(x as f32 + 0.5, y as f32 + 0.5);
                    if !clip_rect.contains(centre) {
                        continue;
                    }
                    let edges = [
                        edge(positions[1], positions[2], centre),
                        edge(positions[2], positions[0], centre),
                        edge(positions[0], positions[1], centre),
                    ];
                    // A pixel on an edge that two triangles share is painted
                    // by one of them only: twice would darken the seams.
                    let inside = (0..3).all(|corner| {
                        let weight = edges[corner] / area;
                        weight > 0.0 || (weight == 0.0 && owns_edge(positions, corner, area))
                    });
                    if !inside {
                        continue;
                    }
                    let weights = edges.map(|edge| (edge / area) as f32);
                    let interpolate = |values: [[f32; 4]; 3]| -> [f32; 4] {
                        std::array::from_fn(|channel| {
                            (0..3).map(|corner| values[corner][channel] * weights[corner]).sum()
                        })
                    };
                    let color = interpolate(colors);
                    let uv = interpolate(uvs.map(|uv| [uv[0], uv[1], 0.0, 0.0]));
                    let texel = software_textures.sample(mesh.texture_id, [uv[0], uv[1]]);
                    let source: [f32; 4] = std::array::from_fn(|channel| color[channel] * texel[channel]);
                    let pixel = &mut self.pixels[y * self.width + x];
                    *pixel = std::array::from_fn(|channel| source[channel] + pixel[channel] * (1.0 - source[3]));
                }
            }
        }
    }

    /// The framebuffer as an image with straight alpha.
    pub(crate) fn into_image(self) -> RgbaImage {
        let bytes = self
            .pixels
            .iter()
            .flat_map(|pixel| {
                let to_byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
                Color32::from_rgba_premultiplied(
                    to_byte(pixel[0]),
                    to_byte(pixel[1]),
                    to_byte(pixel[2]),
                    to_byte(pixel[3]),
                )
                .to_srgba_unmultiplied()
            })
            .collect();
        // The buffer holds exactly four bytes per pixel.
        RgbaImage::from_raw(self.width as u32, self.height as u32, bytes).expect("a buffer of the framebuffer's size")
    }
}

/// Twice the signed area of the triangle `from`, `to`, `point`: positive when
/// `point` is on one side of the edge from `from` to `to`, negative on the
/// other.
///
/// Two triangles that share an edge run it in opposite directions, and must
/// find each pixel centre on opposite sides of it, or a pixel beside it would
/// be painted by neither or by both. Rounding would break that symmetry, so
/// the edge is always measured from the same end, in f64, and negated when it
/// runs the other way.
fn edge(from: Pos2, to: Pos2, point: Pos2) -> f64 {
    if (to.x, to.y) < (from.x, from.y) {
        return -edge(to, from, point);
    }
    let (from_x, from_y) = (f64::from(from.x), f64::from(from.y));
    (f64::from(to.x) - from_x) * (f64::from(point.y) - from_y)
        - (f64::from(to.y) - from_y) * (f64::from(point.x) - from_x)
}

/// Whether the edge opposite `corner` owns the pixel centres on it: the top
/// and left edges do, as GPUs rule.
fn owns_edge(positions: [Pos2; 3], corner: usize, area: f64) -> bool {
    let from = positions[(corner + 1) % 3];
    let to = positions[(corner + 2) % 3];
    let direction = (to - from) * area.signum() as f32;
    // In a triangle wound clockwise on screen, with y down, a top edge runs
    // right and a left edge runs up.
    (direction.y == 0.0 && direction.x > 0.0) || direction.y < 0.0
}

#[cfg(test)]
mod tests {
    use eframe::egui::epaint::{ClippedShape, Shape};
    use eframe::egui::{Context, RawInput, TextureId, vec2};

    use crate::overlay::paint_dimming_around;

    use super::*;

    #[test]
    fn a_translucent_rectangle_blends_each_of_its_pixels_once() {
        // Setup SUT
        let context = Context::default();
        context.run_ui(RawInput::default(), |_ui| {}).drop_without_applying_deltas();
        let mut software_framebuffer = SoftwareFramebuffer::new(8, 8);
        let software_textures = SoftwareTextures::new();

        // Exercise
        let mut mesh = Mesh::with_texture(TextureId::default());
        mesh.add_colored_rect(
            Rect::from_min_max(pos2(2.0, 2.0), pos2(6.0, 6.0)),
            Color32::from_rgba_premultiplied(128, 0, 0, 128),
        );
        let clipped_shapes = vec![ClippedShape::new(Rect::EVERYTHING, Shape::mesh(mesh))];
        let clipped_primitives = context.tessellate(clipped_shapes, 1.0);
        software_framebuffer.paint(&clipped_primitives, &software_textures, 1.0, Vec2::ZERO);

        // Verify
        let image = software_framebuffer.into_image();
        let painted_pixels: Vec<[u8; 4]> = image.pixels().map(|pixel| pixel.0).filter(|pixel| pixel[3] > 0).collect();
        assert_eq!(painted_pixels, vec![[255, 0, 0, 128]; 16]);
    }

    #[test]
    fn a_rectangle_between_pixel_centres_covers_those_on_its_top_and_left_edges_only() {
        // Setup SUT
        let context = Context::default();
        context.run_ui(RawInput::default(), |_ui| {}).drop_without_applying_deltas();
        let mut software_framebuffer = SoftwareFramebuffer::new(8, 8);
        let software_textures = SoftwareTextures::new();

        // Exercise
        let mut mesh = Mesh::with_texture(TextureId::default());
        mesh.add_colored_rect(Rect::from_min_max(pos2(2.5, 2.5), pos2(6.5, 6.5)), Color32::RED);
        let clipped_shapes = vec![ClippedShape::new(Rect::EVERYTHING, Shape::mesh(mesh))];
        let clipped_primitives = context.tessellate(clipped_shapes, 1.0);
        software_framebuffer.paint(&clipped_primitives, &software_textures, 1.0, Vec2::ZERO);

        // Verify
        let image = software_framebuffer.into_image();
        let painted_pixels: Vec<(u32, u32)> =
            image.enumerate_pixels().filter(|(_, _, pixel)| pixel.0[3] > 0).map(|(x, y, _)| (x, y)).collect();
        let expected_pixels: Vec<(u32, u32)> = (2..6).flat_map(|y| (2..6).map(move |x| (x, y))).collect();
        assert_eq!(painted_pixels, expected_pixels);
    }

    #[test]
    fn the_dimming_around_a_target_blends_each_pixel_beside_its_fans_long_edges_once() {
        // Setup SUT
        let context = Context::default();
        let mut software_framebuffer = SoftwareFramebuffer::new(1280, 640);
        let software_textures = SoftwareTextures::new();

        // Exercise
        // The fans from the screen's corners to the hole's rounded corners
        // share long edges at angles that put pixel centres a hair from them.
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 640.0));
        let hole = Rect::from_min_size(pos2(550.5, 288.5), vec2(179.0, 63.0));
        let color = Color32::from_rgba_premultiplied(64, 0, 0, 128);
        let mut full_output = context.run_ui(RawInput::default(), |ui| {
            paint_dimming_around(ui.painter(), screen, hole, 11.5, color);
        });
        full_output.textures_delta.clear();
        let clipped_primitives = context.tessellate(full_output.shapes, 1.0);
        software_framebuffer.paint(&clipped_primitives, &software_textures, 1.0, Vec2::ZERO);

        // Verify
        let image = software_framebuffer.into_image();
        let around_hole = hole.expand(2.0);
        let badly_blended: Vec<(u32, u32, u8)> = image
            .enumerate_pixels()
            .filter(|(x, y, pixel)| !around_hole.contains(pos2(*x as f32 + 0.5, *y as f32 + 0.5)) && pixel.0[3] != 128)
            .map(|(x, y, pixel)| (x, y, pixel.0[3]))
            .collect();
        assert_eq!(badly_blended, Vec::new());
    }
}
