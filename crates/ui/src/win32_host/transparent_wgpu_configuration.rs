use eframe::egui_wgpu::wgpu::{Backends, Dx12SwapchainKind, PowerPreference};
use eframe::egui_wgpu::{SurfaceConfig, WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};

/// wgpu on Direct3D 12 alone, presenting through a DirectComposition visual:
/// of wgpu's surfaces on Windows only that one has transparent pixels, while
/// a swapchain made from the window itself, or Vulkan's, or OpenGL's, is
/// opaque. Every computer that runs Windows 11 has Direct3D 12, in software
/// (WARP) at least, and some have no OpenGL 2.
pub(crate) fn transparent_wgpu_configuration() -> WgpuConfiguration {
    let mut wgpu_setup_create_new = WgpuSetupCreateNew::without_display_handle();
    wgpu_setup_create_new.instance_descriptor.backends = Backends::DX12;
    wgpu_setup_create_new.instance_descriptor.backend_options.dx12.presentation_system =
        Dx12SwapchainKind::DxgiFromVisual;
    // The integrated GPU of a computer that has two: the desktop app lives in
    // the notification area all day, and would otherwise keep a device on
    // the discrete one, as egui-wgpu asks by default, and spend its power.
    wgpu_setup_create_new.power_preference = PowerPreference::LowPower;
    WgpuConfiguration {
        surface: SurfaceConfig::LOW_LATENCY,
        wgpu_setup: WgpuSetup::CreateNew(wgpu_setup_create_new),
        ..WgpuConfiguration::default()
    }
}
