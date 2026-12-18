use cyrano_theme::app_icon;
use eframe::egui::ViewportBuilder;
use eframe::egui_wgpu::{SurfaceConfig, WgpuConfiguration};
use eframe::{EventLoopBuilder, UserEvent};

/// The options of the settings window and the setup wizard: `viewport`, with
/// the application's icon, centred, drawn through wgpu and shown in the Dock.
pub(crate) fn window_options(viewport: ViewportBuilder) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: viewport.with_title("Cyrano").with_icon(app_icon()),
        // Left to the window manager, the window opens where it chooses: in
        // the display's top-left corner on XFCE. eframe centres it by the
        // primary display's size alone, from the desktop's origin: in the
        // middle of the primary display wherever that display is the
        // desktop's first, as with one display. A Wayland compositor places
        // the window itself, whatever is asked.
        centered: true,
        // wgpu presents through Metal on macOS, in step with the display's
        // refresh. Through glow, which macOS only emulates, scrolling was
        // presented at an uneven pace.
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: WgpuConfiguration { surface: surface_config(), ..WgpuConfiguration::default() },
        event_loop_builder: Some(Box::new(show_in_dock)),
        ..Default::default()
    }
}

/// Gives the window a Dock icon and a place in the application switcher,
/// like any application's window, although the bundle declares the desktop app a
/// menu bar application, without them.
#[cfg(target_os = "macos")]
fn show_in_dock(event_loop_builder: &mut EventLoopBuilder<UserEvent>) {
    use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
    event_loop_builder.with_activation_policy(ActivationPolicy::Regular);
}

/// Windows have a taskbar entry of their own on other systems.
#[cfg(not(target_os = "macos"))]
fn show_in_dock(_event_loop_builder: &mut EventLoopBuilder<UserEvent>) {}

/// Presents in step with the display's refresh. On Metal, a latency of one
/// frame gives a swapchain of two drawables, which makes frames miss a
/// ProMotion display's refresh and scrolling judder; a latency of two gives
/// three drawables.
#[cfg(target_os = "macos")]
fn surface_config() -> SurfaceConfig {
    SurfaceConfig::HIGH_THROUGHPUT
}

/// Presents in step with the display's refresh, one frame ahead at most.
#[cfg(not(target_os = "macos"))]
fn surface_config() -> SurfaceConfig {
    SurfaceConfig::LOW_LATENCY
}
