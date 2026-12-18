use std::time::Duration;

use eframe::egui::{
    Context, CursorIcon, FullOutput, Pos2, RawInput, Rect, TexturesDelta, Ui, ViewportId, ViewportInfo, vec2,
};
use objc2::rc::Retained;
use objc2_app_kit::{NSCursor, NSWindow};

use crate::appkit::egui_view::{EguiView, PendingEvents};
use crate::appkit::gpu::Gpu;
use cyrano_theme::Typeface;

/// One of the desktop app's windows, with the egui context that paints it and the
/// surface it is drawn on.
pub(crate) struct DesktopAppWindow {
    /// Declared first, so that it goes before the view it draws into.
    surface: wgpu::Surface<'static>,
    surface_format: wgpu::TextureFormat,
    alpha_mode: wgpu::CompositeAlphaMode,
    configured_size: [u32; 2],
    renderer: egui_wgpu::Renderer,
    pub(crate) context: Context,
    pending_events: PendingEvents,
    shown_cursor_icon: CursorIcon,
    pub(crate) window: Retained<NSWindow>,
    _view: Retained<EguiView>,
}

impl DesktopAppWindow {
    pub(crate) fn new(
        gpu: &Gpu,
        window: Retained<NSWindow>,
        view: Retained<EguiView>,
        pending_events: PendingEvents,
    ) -> Result<DesktopAppWindow, String> {
        // SAFETY: the view lives in this struct, which drops the surface
        // first.
        let surface = unsafe { gpu.surface_for(&Retained::into_super(view.clone())) }?;
        let capabilities = surface.get_capabilities(&gpu.adapter);
        let surface_format = egui_wgpu::preferred_framebuffer_format(&capabilities.formats)
            .map_err(|error| format!("a window's surface: {error}"))?;
        // Metal draws a transparent window only with this mode.
        let alpha_mode = if capabilities.alpha_modes.contains(&wgpu::CompositeAlphaMode::PostMultiplied) {
            wgpu::CompositeAlphaMode::PostMultiplied
        } else {
            return Err("the window's surface cannot be transparent".to_string());
        };
        let renderer = egui_wgpu::Renderer::new(&gpu.device, surface_format, egui_wgpu::RendererOptions::default());
        let context = Context::default();
        Typeface::install(&context);
        Ok(DesktopAppWindow {
            surface,
            surface_format,
            alpha_mode,
            configured_size: [0, 0],
            renderer,
            context,
            pending_events,
            shown_cursor_icon: CursorIcon::Default,
            window,
            _view: view,
        })
    }

    /// Runs `paint` for a frame at `time`, in seconds, and draws the result.
    /// Returns how soon egui wants the next frame.
    pub(crate) fn paint(&mut self, gpu: &Gpu, time: f64, paint: impl FnMut(&mut Ui)) -> Duration {
        let raw_input = self.raw_input(time);
        let full_output = self.context.run_ui(raw_input, paint);
        let repaint_delay = full_output
            .viewport_output
            .get(&ViewportId::ROOT)
            .map_or(Duration::MAX, |viewport_output| viewport_output.repaint_delay);
        self.show_cursor_icon(full_output.platform_output.cursor_icon);
        self.draw(gpu, full_output);
        repaint_delay
    }

    /// Shows the cursor that egui asks for, such as the pointing hand over a
    /// button, only while the pointer is over this window: elsewhere the
    /// cursor belongs to the application beneath.
    fn show_cursor_icon(&mut self, cursor_icon: CursorIcon) {
        if cursor_icon == self.shown_cursor_icon {
            return;
        }
        self.shown_cursor_icon = cursor_icon;
        if !self.context.input(|input| input.pointer.has_pointer()) {
            return;
        }
        #[expect(clippy::wildcard_enum_match_arm, reason = "egui's cursors, of which the panel shows only two")]
        let cursor = match cursor_icon {
            CursorIcon::PointingHand => NSCursor::pointingHandCursor(),
            _ => NSCursor::arrowCursor(),
        };
        cursor.set();
    }

    fn pixels_per_point(&self) -> f32 {
        self.window.backingScaleFactor() as f32
    }

    fn size_in_points(&self) -> eframe::egui::Vec2 {
        let content_size = self.window.contentLayoutRect().size;
        vec2(content_size.width as f32, content_size.height as f32)
    }

    fn raw_input(&self, time: f64) -> RawInput {
        let pixels_per_point = self.pixels_per_point();
        let mut raw_input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size_in_points())),
            time: Some(time),
            focused: true,
            events: std::mem::take(&mut *self.pending_events.borrow_mut()),
            ..RawInput::default()
        };
        raw_input.viewports.insert(
            ViewportId::ROOT,
            ViewportInfo { native_pixels_per_point: Some(pixels_per_point), ..ViewportInfo::default() },
        );
        raw_input
    }

    fn draw(&mut self, gpu: &Gpu, mut full_output: FullOutput) {
        let pixels_per_point = full_output.pixels_per_point;
        let size_in_pixels = (self.size_in_points() * self.pixels_per_point()).round();
        let size_in_pixels = [size_in_pixels.x.max(1.0) as u32, size_in_pixels.y.max(1.0) as u32];
        for (texture_id, image_deltas) in &full_output.textures_delta.set {
            for image_delta in image_deltas {
                self.renderer.update_texture(&gpu.device, &gpu.queue, *texture_id, image_delta);
            }
        }
        if self.configured_size != size_in_pixels {
            self.configure_surface(gpu, size_in_pixels);
        }
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "wgpu's outcomes, of which any but a texture skips the frame"
        )]
        let surface_texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture)
            | wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            // The next frame configures the surface again and draws.
            _other => {
                self.configured_size = [0, 0];
                self.context.request_repaint();
                self.free_textures(&mut full_output.textures_delta);
                return;
            }
        };
        let clipped_primitives = self.context.tessellate(full_output.shapes, pixels_per_point);
        let screen_descriptor = egui_wgpu::ScreenDescriptor { size_in_pixels, pixels_per_point };
        let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let user_command_buffers = self.renderer.update_buffers(
            &gpu.device,
            &gpu.queue,
            &mut encoder,
            &clipped_primitives,
            &screen_descriptor,
        );
        let target_view = surface_texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
        {
            let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("desktop app window"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.renderer.render(&mut render_pass.forget_lifetime(), &clipped_primitives, &screen_descriptor);
        }
        gpu.queue.submit(user_command_buffers.into_iter().chain(std::iter::once(encoder.finish())));
        gpu.queue.present(surface_texture);
        self.free_textures(&mut full_output.textures_delta);
    }

    /// Frees the textures that egui no longer paints, once the frame is drawn
    /// or skipped. The frame's textures delta is then applied whole, and
    /// emptied, as egui checks in debug builds.
    fn free_textures(&mut self, textures_delta: &mut TexturesDelta) {
        for texture_id in &textures_delta.free {
            self.renderer.free_texture(texture_id);
        }
        textures_delta.clear();
    }

    fn configure_surface(&mut self, gpu: &Gpu, size_in_pixels: [u32; 2]) {
        let Some(default_configuration) =
            self.surface.get_default_config(&gpu.adapter, size_in_pixels[0], size_in_pixels[1])
        else {
            return;
        };
        let surface_configuration = wgpu::SurfaceConfiguration {
            format: self.surface_format,
            alpha_mode: self.alpha_mode,
            view_formats: vec![self.surface_format],
            ..default_configuration
        };
        self.surface.configure(&gpu.device, &surface_configuration);
        self.configured_size = size_in_pixels;
    }
}
