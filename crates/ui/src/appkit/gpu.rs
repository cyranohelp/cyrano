use std::ptr::NonNull;

use objc2::rc::Retained;
use objc2_app_kit::NSView;
use raw_window_handle::{AppKitDisplayHandle, AppKitWindowHandle, RawDisplayHandle, RawWindowHandle};

/// The graphics device that both windows draw with.
pub(crate) struct Gpu {
    instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
}

impl Gpu {
    pub(crate) fn new() -> Result<Gpu, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::METAL,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            ..Default::default()
        }))
        .map_err(|error| format!("no graphics adapter: {error}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|error| format!("no graphics device: {error}"))?;
        Ok(Gpu { instance, adapter, device, queue })
    }

    /// A surface that draws into `view`.
    ///
    /// # Safety
    ///
    /// `view` must outlive the surface.
    pub(crate) unsafe fn surface_for(&self, view: &Retained<NSView>) -> Result<wgpu::Surface<'static>, String> {
        let raw_view = NonNull::from(&**view).cast();
        let target = wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::AppKit(AppKitDisplayHandle::new())),
            raw_window_handle: RawWindowHandle::AppKit(AppKitWindowHandle::new(raw_view)),
        };
        // SAFETY: the caller keeps the view alive for as long as the surface.
        unsafe { self.instance.create_surface_unsafe(target) }.map_err(|error| format!("a window's surface: {error}"))
    }
}
