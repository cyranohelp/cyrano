use cyrano_ai_support_session::{Language, State};
use eframe::egui::vec2;
use image::RgbaImage;

use crate::offscreen::render_scene;

/// The scene image of what the desktop app shows over a screenshot `width` by
/// `height` pixels, at `scale_factor` pixels per point, when its state is
/// `state` and its language `language`: its scene, the overlay and the panel,
/// alone, once settled, over transparency, to lay over the screenshot.
pub fn render_scene_image(width: u32, height: u32, scale_factor: f32, state: State, language: Language) -> RgbaImage {
    let screen_size = vec2(width as f32, height as f32) / scale_factor;
    render_scene(screen_size, scale_factor, state, language, |_, _, _| {})
}
