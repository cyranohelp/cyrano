use std::collections::HashMap;

use eframe::egui::{Color32, ColorImage, ImageData, TextureFilter, TextureId, TexturesDelta};

/// The textures of one egui context, as its renderer would hold them: its
/// fonts' atlas and the images it loaded, kept up to date frame by frame.
pub(crate) struct SoftwareTextures {
    textures: HashMap<TextureId, SoftwareTexture>,
}

struct SoftwareTexture {
    image: ColorImage,
    filter: TextureFilter,
}

impl SoftwareTextures {
    pub(crate) fn new() -> SoftwareTextures {
        SoftwareTextures { textures: HashMap::new() }
    }

    /// Applies a frame's new textures and patches. Its freed textures are
    /// freed by `free`, after the frame is painted.
    pub(crate) fn set(&mut self, textures_delta: &TexturesDelta) {
        for (texture_id, image_deltas) in &textures_delta.set {
            for image_delta in image_deltas {
                let ImageData::Color(patch) = &image_delta.image;
                match image_delta.pos {
                    None => {
                        let filter = image_delta.options.magnification;
                        self.textures.insert(*texture_id, SoftwareTexture { image: (**patch).clone(), filter });
                    }
                    Some([left, top]) => {
                        // egui patches only a texture that it set whole before.
                        let Some(texture) = self.textures.get_mut(texture_id) else {
                            continue;
                        };
                        let width = texture.image.width();
                        for row in 0..patch.height() {
                            let source = &patch.pixels()[row * patch.width()..(row + 1) * patch.width()];
                            let start = (top + row) * width + left;
                            texture.image.pixels_mut()[start..start + patch.width()].copy_from_slice(source);
                        }
                    }
                }
            }
        }
    }

    /// Frees a frame's freed textures, after it is painted. The frame's
    /// textures delta is then applied whole, and emptied, as egui checks in
    /// debug builds.
    pub(crate) fn free(&mut self, textures_delta: &mut TexturesDelta) {
        for texture_id in &textures_delta.free {
            self.textures.remove(texture_id);
        }
        textures_delta.clear();
    }

    /// The premultiplied colour of `texture_id` at `uv`, from 0 to 1 per
    /// channel, clamped to its edges; white for a texture it does not hold,
    /// which the tests' meshes rely on. Mipmaps are not sampled, so an image
    /// drawn smaller than its texture, such as the mascot, has rougher edges
    /// than on a display that samples them.
    pub(crate) fn sample(&self, texture_id: TextureId, uv: [f32; 2]) -> [f32; 4] {
        let Some(texture) = self.textures.get(&texture_id) else {
            return [1.0; 4];
        };
        let [width, height] = texture.image.resolution();
        let x = uv[0] * width as f32 - 0.5;
        let y = uv[1] * height as f32 - 0.5;
        let texel = |column: f32, row: f32| -> [f32; 4] {
            let column = (column as isize).clamp(0, width as isize - 1) as usize;
            let row = (row as isize).clamp(0, height as isize - 1) as usize;
            channels(texture.image.pixels()[row * width + column])
        };
        match texture.filter {
            TextureFilter::Nearest => texel(x.round(), y.round()),
            TextureFilter::Linear => {
                let (left, top) = (x.floor(), y.floor());
                let (right_share, bottom_share) = (x - left, y - top);
                let [top_left, top_right, bottom_left, bottom_right] =
                    [texel(left, top), texel(left + 1.0, top), texel(left, top + 1.0), texel(left + 1.0, top + 1.0)];
                std::array::from_fn(|channel| {
                    let top_row = top_left[channel] + (top_right[channel] - top_left[channel]) * right_share;
                    let bottom_row =
                        bottom_left[channel] + (bottom_right[channel] - bottom_left[channel]) * right_share;
                    top_row + (bottom_row - top_row) * bottom_share
                })
            }
        }
    }
}

/// A colour's premultiplied channels, from 0 to 1.
pub(crate) fn channels(color: Color32) -> [f32; 4] {
    color.to_array().map(|channel| f32::from(channel) / 255.0)
}
