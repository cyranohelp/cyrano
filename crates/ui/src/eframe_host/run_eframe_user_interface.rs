use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};

use cyrano_ai_support_session::{Command, PublishedState};
use cyrano_theme::app_icon;
use eframe::egui::{ViewportBuilder, vec2};
use eframe::{EventLoopBuilder, UserEvent};
use winit::platform::x11::EventLoopBuilderExtX11;

use crate::desktop_app_scene::DesktopAppScene;
use crate::eframe_host::above_every_window::above_every_window;
use crate::eframe_host::eframe_app::EframeApp;
use crate::eframe_host::randr_monitors::RandrMonitors;
use crate::eframe_host::watched_gnome_displays::WatchedGnomeDisplays;
use crate::shortcut_listener::ShortcutSystem;
use crate::text::UserInterfaceText;
use crate::tray_icon::TrayMenuActions;
use crate::tray_icon_and_shortcut::TrayIconAndShortcut;
use crate::{DisplayServer, UserInterfaceConfiguration};
use cyrano_theme::Typeface;

/// Runs the user interface in eframe's windows, on the systems where the
/// desktop app does not make its own: X11 windows, through XWayland under
/// Wayland, where the shortcuts go through the global shortcuts portal on
/// `desktop_portal_connection`.
pub(crate) fn run_eframe_user_interface(
    published_state: PublishedState,
    commands: Sender<Command>,
    user_interface_configuration: UserInterfaceConfiguration,
    configurations: Receiver<UserInterfaceConfiguration>,
    open_settings: Arc<dyn Fn() + Send + Sync>,
    desktop_portal_connection: Option<zbus::Connection>,
) -> Result<(), String> {
    let user_interface_text = UserInterfaceText::of(user_interface_configuration.language);
    let display_server = DisplayServer::of_desktop_session();
    // Borderless, transparent and above every window. eframe gives the root
    // viewport's icon to the panel too.
    let overlay = ViewportBuilder::default()
        .with_title(user_interface_text.overlay_title)
        .with_icon(app_icon())
        .with_decorations(false)
        .with_transparent(true)
        .with_mouse_passthrough(true)
        .with_resizable(false)
        .with_has_shadow(false)
        .with_position([0.0, 0.0])
        .with_inner_size(vec2(1280.0, 800.0));
    let native_options = eframe::NativeOptions {
        viewport: above_every_window(overlay, display_server),
        renderer: eframe::Renderer::Glow,
        event_loop_builder: Some(Box::new(on_x11)),
        ..Default::default()
    };
    let (quit_sender, quit_receiver) = mpsc::channel();
    eframe::run_native(
        "cyrano",
        native_options,
        Box::new(move |creation_context| {
            let context = creation_context.egui_ctx.clone();
            Typeface::install(&context);
            let listener_context = context.clone();
            published_state.add_listener(move || listener_context.request_repaint());
            let wake_context = context.clone();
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
                shortcut_system(display_server, desktop_portal_connection),
            )?;
            let randr_monitors = RandrMonitors::connect()?;
            let gnome_displays = watch_gnome_displays(display_server, &context);
            let desktop_app_scene = DesktopAppScene::new(&context, published_state, commands, user_interface_text);
            Ok(Box::new(EframeApp::new(
                desktop_app_scene,
                quit_receiver,
                tray_icon_and_shortcut,
                randr_monitors,
                gnome_displays,
                display_server,
                user_interface_text,
            )))
        }),
    )
    .map_err(|error| error.to_string())
}

/// What makes the shortcuts work in any application under `display_server`:
/// on X11, global-hotkey's key grabs; under Wayland, where a grab through
/// XWayland sees a key only while an X11 window has the focus, the global
/// shortcuts portal on `desktop_portal_connection`.
fn shortcut_system(
    display_server: DisplayServer,
    desktop_portal_connection: Option<zbus::Connection>,
) -> ShortcutSystem {
    match (display_server, desktop_portal_connection) {
        (DisplayServer::X11, _) => ShortcutSystem::GlobalHotKey,
        (DisplayServer::Wayland, Some(desktop_portal_connection)) => {
            ShortcutSystem::GlobalShortcutsPortal(desktop_portal_connection)
        }
        (DisplayServer::Wayland, None) => {
            ShortcutSystem::Unavailable("no connection to the desktop portal, which binds them under Wayland".into())
        }
    }
}

/// Makes the windows X11's, whatever the display server: under Wayland,
/// XWayland's (see `above_every_window`). From any thread, not only the main
/// one, which winit asks for by default for macOS's sake: X11 does not, and
/// the tests of the windows against GNOME Shell run the user interface on a
/// thread of the test harness.
fn on_x11(event_loop_builder: &mut EventLoopBuilder<UserEvent>) {
    event_loop_builder.with_x11().with_any_thread(true);
}

/// GNOME's displays, under Wayland, where XWayland's monitors are in pixels
/// of their own. On a desktop of Wayland other than GNOME, the overlay takes
/// the pixels of RandR's primary monitor for the display's own.
fn watch_gnome_displays(
    display_server: DisplayServer,
    context: &eframe::egui::Context,
) -> Option<WatchedGnomeDisplays> {
    match display_server {
        DisplayServer::X11 => None,
        DisplayServer::Wayland => {
            let wake_context = context.clone();
            WatchedGnomeDisplays::watch(move || wake_context.request_repaint())
                .inspect_err(|error| {
                    eprintln!("cyrano: the overlay takes RandR's pixels for the display's own: {error}");
                })
                .ok()
        }
    }
}
