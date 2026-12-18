use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{Command, PublishedState};
use eframe::egui::{Pos2, Rect, vec2};
use objc2::MainThreadMarker;
use objc2_foundation::NSRect;

use crate::UserInterfaceConfiguration;
use crate::appkit::desktop_app_window::DesktopAppWindow;
use crate::appkit::egui_view::EguiView;
use crate::appkit::frame_requests::request_frame;
use crate::appkit::gpu::Gpu;
use crate::appkit::window_setup::{appkit_frame, overlay_window, panel_window, primary_display_frame};
use crate::desktop_app_scene::{DesktopAppScene, PanelShowing};
use crate::overlay::ScreenMapping;
use crate::overlay_geometry::OverlayGeometry;
use crate::shortcut_listener::ShortcutSystem;
use crate::text::UserInterfaceText;
use crate::tray_icon::TrayMenuActions;
use crate::tray_icon_and_shortcut::TrayIconAndShortcut;

/// What follows a frame.
pub(crate) enum FrameOutcome {
    /// The next frame, after this long at the latest; `Duration::MAX` for
    /// none until something asks.
    Continue(Duration),
    /// The tray menu asked to quit.
    Quit,
}

/// The overlay and the panel in the desktop app's own windows. The panel's window
/// stays, hidden between AI support sessions.
pub(crate) struct AppKitHost {
    main_thread_marker: MainThreadMarker,
    desktop_app_scene: DesktopAppScene,
    /// Declared before the GPU, which the windows' surfaces need.
    overlay: DesktopAppWindow,
    panel: DesktopAppWindow,
    gpu: Gpu,
    quit_receiver: Receiver<()>,
    started: Instant,
    overlay_catches_clicks: bool,
    panel_frame: NSRect,
    tray_icon_and_shortcut: TrayIconAndShortcut,
}

impl AppKitHost {
    pub(crate) fn new(
        main_thread_marker: MainThreadMarker,
        published_state: PublishedState,
        commands: Sender<Command>,
        user_interface_configuration: UserInterfaceConfiguration,
        configurations: Receiver<UserInterfaceConfiguration>,
        open_settings: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<AppKitHost, String> {
        let user_interface_text = UserInterfaceText::of(user_interface_configuration.language);
        let gpu = Gpu::new()?;
        let display_frame = primary_display_frame(main_thread_marker);
        let (overlay_view, overlay_events) = EguiView::new(main_thread_marker, display_frame);
        let overlay_window =
            overlay_window(main_thread_marker, display_frame, &overlay_view, user_interface_text.overlay_title);
        let overlay = DesktopAppWindow::new(&gpu, overlay_window, overlay_view, overlay_events)?;
        let (panel_view, panel_events) = EguiView::new(main_thread_marker, NSRect::ZERO);
        let panel_window = panel_window(main_thread_marker, &panel_view, user_interface_text.panel_title);
        let panel = DesktopAppWindow::new(&gpu, panel_window, panel_view, panel_events)?;
        overlay.window.orderFrontRegardless();
        let (quit_sender, quit_receiver) = mpsc::channel();
        let tray_icon_and_shortcut = TrayIconAndShortcut::start(
            &commands,
            TrayMenuActions { commands: commands.clone(), quit_sender, wake: Arc::new(request_frame), open_settings },
            &published_state,
            user_interface_configuration,
            configurations,
            ShortcutSystem::GlobalHotKey,
        )?;
        published_state.add_listener(request_frame);
        Ok(AppKitHost {
            main_thread_marker,
            desktop_app_scene: DesktopAppScene::new(&overlay.context, published_state, commands, user_interface_text),
            overlay,
            panel,
            gpu,
            quit_receiver,
            started: Instant::now(),
            overlay_catches_clicks: false,
            panel_frame: NSRect::ZERO,
            tray_icon_and_shortcut,
        })
    }

    pub(crate) fn frame(&mut self) -> FrameOutcome {
        if self.quit_receiver.try_recv().is_ok() {
            self.desktop_app_scene.send(Command::Cancel);
            return FrameOutcome::Quit;
        }
        if let Some(user_interface_text) = self.tray_icon_and_shortcut.apply_new_configuration() {
            self.desktop_app_scene.change_text(user_interface_text);
        }
        let display_frame = self.follow_primary_display();
        let overlay_geometry = OverlayGeometry {
            screen: Rect::from_min_size(
                Pos2::ZERO,
                vec2(display_frame.size.width as f32, display_frame.size.height as f32),
            ),
            origin: Pos2::ZERO,
            screen_mapping: ScreenMapping {
                overlay_origin: Pos2::ZERO,
                display_pixels_per_point: self.overlay.window.backingScaleFactor() as f32,
            },
        };
        let time = self.started.elapsed().as_secs_f64();
        let mut overlay_frame = None;
        let desktop_app_scene = &mut self.desktop_app_scene;
        let overlay_repaint_delay = self.overlay.paint(&self.gpu, time, |ui| {
            overlay_frame = Some(desktop_app_scene.paint_overlay_frame(ui, &overlay_geometry));
        });
        let Some(overlay_frame) = overlay_frame else {
            return FrameOutcome::Continue(overlay_repaint_delay);
        };
        if overlay_frame.catches_clicks != self.overlay_catches_clicks {
            self.overlay.window.setIgnoresMouseEvents(!overlay_frame.catches_clicks);
            self.overlay_catches_clicks = overlay_frame.catches_clicks;
        }
        let panel_repaint_delay = match &overlay_frame.panel_showing {
            Some(panel_showing) => self.show_panel(panel_showing, &overlay_geometry, display_frame, time),
            None => {
                self.panel.window.orderOut(None);
                Duration::MAX
            }
        };
        FrameOutcome::Continue(overlay_repaint_delay.min(panel_repaint_delay))
    }

    /// Keeps the overlay over the primary display when the displays change.
    fn follow_primary_display(&self) -> NSRect {
        let display_frame = primary_display_frame(self.main_thread_marker);
        if self.overlay.window.frame() != display_frame {
            self.overlay.window.setFrame_display(display_frame, true);
        }
        display_frame
    }

    fn show_panel(
        &mut self,
        panel_showing: &PanelShowing,
        overlay_geometry: &OverlayGeometry,
        display_frame: NSRect,
        time: f64,
    ) -> Duration {
        let panel_frame = appkit_frame(panel_showing.staging.window_rect(), display_frame);
        if self.panel_frame != panel_frame {
            self.panel.window.setFrame_display(panel_frame, false);
            self.panel_frame = panel_frame;
        }
        if !self.panel.window.isVisible() {
            self.panel.window.orderFrontRegardless();
        }
        let desktop_app_scene = &mut self.desktop_app_scene;
        self.panel.paint(&self.gpu, time, |ui| {
            desktop_app_scene.paint_panel_frame(ui, panel_showing, overlay_geometry);
        })
    }
}
