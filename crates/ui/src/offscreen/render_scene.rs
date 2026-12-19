use std::sync::mpsc;

use cyrano_ai_support_session::{Language, PublishedState, State};
use cyrano_theme::Typeface;
use eframe::egui::{Context, FullOutput, Painter, Pos2, RawInput, Rect, Vec2, ViewportId, ViewportInfo};
use image::RgbaImage;

use crate::desktop_app_scene::DesktopAppScene;
use crate::offscreen::software_framebuffer::SoftwareFramebuffer;
use crate::offscreen::software_textures::SoftwareTextures;
use crate::overlay::{ScreenMapping, marked_target};
use crate::overlay_geometry::OverlayGeometry;
use crate::text::UserInterfaceText;

/// Between two frames, in seconds: the display's refresh, roughly.
const FRAME_INTERVAL: f64 = 1.0 / 30.0;
/// How long the case runs before the image is taken, in seconds: long enough
/// for the panel and the mascot to fade in, for the panel to learn its height
/// and to finish the move that follows, a second, and for the mascot's
/// expression to settle.
const SETTLING_TIME: f64 = 4.0;
/// The image of the desktop app showing `state` in `language` on a screen
/// of `screen_size` points, at `pixels_per_point`, once the overlay and the
/// panel have settled: `paint_background` paints the screen under them, given
/// the screen and the target that the overlay marks, if any, and leaves it
/// transparent if it paints nothing. As on the display, the overlay covers the
/// screen and the panel's window sits where the scene puts it. Each is painted
/// by its own egui context, as AppKit's host has them; eframe's host paints
/// the panel as an immediate viewport of the overlay's context, with the same
/// output.
pub(crate) fn render_scene(
    screen_size: Vec2,
    pixels_per_point: f32,
    state: State,
    language: Language,
    paint_background: impl Fn(&Painter, Rect, Option<Rect>),
) -> RgbaImage {
    let screen = Rect::from_min_size(Pos2::ZERO, screen_size);
    let overlay_geometry = OverlayGeometry {
        screen,
        origin: Pos2::ZERO,
        screen_mapping: ScreenMapping { overlay_origin: Pos2::ZERO, display_pixels_per_point: pixels_per_point },
    };
    let target = marked_target(&state.phase, &overlay_geometry.screen_mapping);
    let overlay_context = Context::default();
    Typeface::install(&overlay_context);
    let panel_context = Context::default();
    Typeface::install(&panel_context);
    // The panel's buttons and the panel's area are sent here, and go
    // nowhere.
    let (commands, _command_receiver) = mpsc::channel();
    let mut desktop_app_scene =
        DesktopAppScene::new(&overlay_context, PublishedState::new(state), commands, UserInterfaceText::of(language));
    let mut overlay_textures = SoftwareTextures::new();
    let mut panel_textures = SoftwareTextures::new();
    let mut last_overlay_output = None;
    let mut last_panel_output = None;
    let frame_count = (SETTLING_TIME / FRAME_INTERVAL).ceil() as u32;
    for frame in 0..=frame_count {
        let time = f64::from(frame) * FRAME_INTERVAL;
        let mut overlay_frame = None;
        let mut overlay_output = overlay_context.run_ui(raw_input(screen.size(), pixels_per_point, time), |ui| {
            paint_background(ui.painter(), screen, target);
            overlay_frame = Some(desktop_app_scene.paint_overlay_frame(ui, &overlay_geometry));
        });
        overlay_textures.set(&overlay_output.textures_delta);
        let panel_showing = overlay_frame.and_then(|overlay_frame| overlay_frame.panel_showing);
        let mut panel_output = panel_showing.map(|panel_showing| {
            let window_size = panel_showing.staging.window_rect().size();
            let panel_output = panel_context.run_ui(raw_input(window_size, pixels_per_point, time), |ui| {
                desktop_app_scene.paint_panel_frame(ui, &panel_showing, &overlay_geometry);
            });
            panel_textures.set(&panel_output.textures_delta);
            (panel_showing.staging.window_rect().min, panel_output)
        });
        // The last frame's textures are freed after it is painted.
        if frame < frame_count {
            overlay_textures.free(&mut overlay_output.textures_delta);
            if let Some((_, panel_output)) = &mut panel_output {
                panel_textures.free(&mut panel_output.textures_delta);
            }
        }
        last_overlay_output = Some(overlay_output);
        last_panel_output = panel_output;
    }
    let size_in_pixels = (screen.size() * pixels_per_point).round();
    let mut software_framebuffer = SoftwareFramebuffer::new(size_in_pixels.x as usize, size_in_pixels.y as usize);
    if let Some(overlay_output) = last_overlay_output {
        paint_output(&mut software_framebuffer, &overlay_context, overlay_output, &mut overlay_textures, Vec2::ZERO);
    }
    if let Some((window_origin, panel_output)) = last_panel_output {
        let origin = (window_origin.to_vec2() * pixels_per_point).round();
        paint_output(&mut software_framebuffer, &panel_context, panel_output, &mut panel_textures, origin);
    }
    software_framebuffer.into_image()
}

/// A frame of a window `size` points wide and high, at `pixels_per_point`
/// and `time` seconds, without input.
fn raw_input(size: Vec2, pixels_per_point: f32, time: f64) -> RawInput {
    let mut raw_input =
        RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), time: Some(time), ..RawInput::default() };
    raw_input.viewports.insert(
        ViewportId::ROOT,
        ViewportInfo { native_pixels_per_point: Some(pixels_per_point), ..ViewportInfo::default() },
    );
    raw_input
}

/// Paints a window's frame on the framebuffer, its top-left corner at
/// `origin` pixels, then frees its freed textures.
fn paint_output(
    software_framebuffer: &mut SoftwareFramebuffer,
    context: &Context,
    mut full_output: FullOutput,
    software_textures: &mut SoftwareTextures,
    origin: Vec2,
) {
    let pixels_per_point = full_output.pixels_per_point;
    let clipped_primitives = context.tessellate(full_output.shapes, pixels_per_point);
    software_framebuffer.paint(&clipped_primitives, software_textures, pixels_per_point, origin);
    software_textures.free(&mut full_output.textures_delta);
}
