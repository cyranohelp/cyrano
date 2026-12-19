use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};

use cyrano_ai_support_session::{Command, PublishedState};
use cyrano_theme::{Typeface, app_icon};
use eframe::egui::{ViewportBuilder, vec2};
use eframe::{CreationContext, EventLoopBuilder, UserEvent};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::HWND;
use winit::platform::windows::EventLoopBuilderExtWindows;

use crate::UserInterfaceConfiguration;
use crate::desktop_app_scene::DesktopAppScene;
use crate::shortcut_listener::ShortcutSystem;
use crate::text::UserInterfaceText;
use crate::tray_icon::TrayMenuActions;
use crate::tray_icon_and_shortcut::TrayIconAndShortcut;
use crate::win32_host::transparent_wgpu_configuration::transparent_wgpu_configuration;
use crate::win32_host::win32_app::Win32App;

/// Runs the user interface in eframe's windows on Windows, until the tray
/// menu ends it.
pub(crate) fn run_win32_user_interface(
    published_state: PublishedState,
    commands: Sender<Command>,
    user_interface_configuration: UserInterfaceConfiguration,
    configurations: Receiver<UserInterfaceConfiguration>,
    open_settings: Arc<dyn Fn() + Send + Sync>,
) -> Result<(), String> {
    let user_interface_text = UserInterfaceText::of(user_interface_configuration.language);
    // Borderless, transparent and always on top; `Win32App` keeps it from
    // taking focus, which no option of eframe's does.
    let overlay = ViewportBuilder::default()
        .with_title(user_interface_text.overlay_title)
        .with_icon(app_icon())
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_mouse_passthrough(true)
        .with_resizable(false)
        .with_taskbar(false)
        .with_active(false)
        .with_position([0.0, 0.0])
        .with_inner_size(vec2(1280.0, 800.0));
    // eframe returns every error of its start, the windows', the GPU's and
    // the user interface's, as it returns, which it does since it runs and
    // returns.
    let native_options = eframe::NativeOptions {
        viewport: overlay,
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: transparent_wgpu_configuration(),
        event_loop_builder: Some(Box::new(from_any_thread)),
        run_and_return: true,
        ..Default::default()
    };
    eframe::run_native(
        "cyrano",
        native_options,
        Box::new(move |creation_context| {
            let win32_app = start_win32_app(
                creation_context,
                published_state,
                commands,
                user_interface_configuration,
                configurations,
                open_settings,
            )?;
            Ok(Box::new(win32_app))
        }),
    )
    .map_err(|error| format!("the windows: {error}"))
}

/// Lets the event loop run on any thread, not only the main one, which winit
/// asks for by default: Windows does not, and the tests of the windows run
/// the user interface on a thread of the test harness. winit's event loop
/// registers a window of its own for the raw input of the mouse and the
/// keyboard as it starts, which Windows gives one window of a process only:
/// the pointer and key observers take it back at their next poll.
fn from_any_thread(event_loop_builder: &mut EventLoopBuilder<UserEvent>) {
    event_loop_builder.with_any_thread(true);
}

/// The user interface, once eframe has made the overlay's window: the tray
/// icon and the shortcut, which wake it, and the scene.
fn start_win32_app(
    creation_context: &CreationContext<'_>,
    published_state: PublishedState,
    commands: Sender<Command>,
    user_interface_configuration: UserInterfaceConfiguration,
    configurations: Receiver<UserInterfaceConfiguration>,
    open_settings: Arc<dyn Fn() + Send + Sync>,
) -> Result<Win32App, String> {
    let Ok(RawWindowHandle::Win32(win32_handle)) = creation_context.window_handle().map(|handle| handle.as_raw())
    else {
        return Err("the overlay has no window of Windows's own".to_string());
    };
    let overlay_window = win32_handle.hwnd.get() as HWND;
    let context = creation_context.egui_ctx.clone();
    Typeface::install(&context);
    let listener_context = context.clone();
    published_state.add_listener(move || listener_context.request_repaint());
    let wake_context = context.clone();
    let user_interface_text = UserInterfaceText::of(user_interface_configuration.language);
    let (quit_sender, quit_receiver) = mpsc::channel();
    let tray_icon_and_shortcut = TrayIconAndShortcut::start(
        &commands,
        TrayMenuActions {
            commands: commands.clone(),
            quit_sender,
            wake: Arc::new(move || wake_context.request_repaint()),
            open_settings,
        },
        &published_state,
        user_interface_configuration,
        configurations,
        ShortcutSystem::GlobalHotKey,
    )?;
    let desktop_app_scene = DesktopAppScene::new(&context, published_state.clone(), commands, user_interface_text);
    Ok(Win32App::new(
        desktop_app_scene,
        published_state,
        overlay_window,
        quit_receiver,
        tray_icon_and_shortcut,
        user_interface_text,
    ))
}
