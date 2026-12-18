use std::sync::mpsc::Receiver;

use cyrano_ai_support_session::Command;
use eframe::egui::{Context, Pos2, Rect, Ui, ViewportBuilder, ViewportCommand, ViewportId, vec2};

use crate::DisplayServer;
use crate::desktop_app_scene::{DesktopAppScene, PanelShowing};
use crate::eframe_host::above_every_window::above_every_window;
use crate::eframe_host::frame_watchdog::FrameWatchdog;
use crate::eframe_host::managed_windows::ManagedWindows;
use crate::eframe_host::overlay_size::overlay_size;
use crate::eframe_host::overlay_visibility::OverlayVisibility;
use crate::eframe_host::primary_display_in_root_window::PrimaryDisplayInRootWindow;
use crate::eframe_host::randr_monitors::RandrMonitors;
use crate::eframe_host::watched_gnome_displays::WatchedGnomeDisplays;
use crate::overlay::ScreenMapping;
use crate::overlay_geometry::OverlayGeometry;
use crate::text::UserInterfaceText;
use crate::tray_icon_and_shortcut::TrayIconAndShortcut;

/// The windows through eframe: the overlay is the root viewport, the panel an
/// immediate viewport created after it, so that it stays above the overlay.
/// The panel's window exists only during an AI support session, and while it fades out.
pub(crate) struct EframeApp {
    desktop_app_scene: DesktopAppScene,
    quit_receiver: Receiver<()>,
    overlay_catches_clicks: bool,
    /// Whether the overlay is a point short of the primary display for one
    /// frame, after it changed whether it catches clicks.
    overlay_shortened: bool,
    randr_monitors: RandrMonitors,
    /// Under Wayland on GNOME, GNOME's displays.
    gnome_displays: Option<WatchedGnomeDisplays>,
    /// Where the primary display was found last; `None` before the first
    /// frame.
    primary_display_in_root_window: Option<PrimaryDisplayInRootWindow>,
    /// The primary display's rectangle in the root window's points, which the
    /// overlay covers; `None` before the first frame.
    primary_display_rect: Option<Rect>,
    display_server: DisplayServer,
    /// On X11, what the desktop app asks of the window manager about its
    /// windows once it manages them.
    managed_windows: Option<ManagedWindows>,
    tray_icon_and_shortcut: TrayIconAndShortcut,
    user_interface_text: &'static UserInterfaceText,
    /// Started at the first logic pass, with eframe's context.
    frame_watchdog: Option<FrameWatchdog>,
    overlay_visibility: OverlayVisibility,
}

impl EframeApp {
    pub(crate) fn new(
        desktop_app_scene: DesktopAppScene,
        quit_receiver: Receiver<()>,
        tray_icon_and_shortcut: TrayIconAndShortcut,
        randr_monitors: RandrMonitors,
        gnome_displays: Option<WatchedGnomeDisplays>,
        display_server: DisplayServer,
        user_interface_text: &'static UserInterfaceText,
    ) -> Self {
        EframeApp {
            desktop_app_scene,
            quit_receiver,
            overlay_catches_clicks: false,
            overlay_shortened: false,
            randr_monitors,
            gnome_displays,
            primary_display_in_root_window: None,
            primary_display_rect: None,
            display_server,
            managed_windows: match display_server {
                DisplayServer::X11 => ManagedWindows::connect()
                    .inspect_err(|problem| eprintln!("cyrano: the windows' window manager: {problem}"))
                    .ok(),
                DisplayServer::Wayland => None,
            },
            tray_icon_and_shortcut,
            user_interface_text,
            frame_watchdog: None,
            overlay_visibility: OverlayVisibility::default(),
        }
    }

    /// Ends the user interface when the tray menu asked to.
    fn end_when_asked(&mut self, context: &Context) {
        if self.quit_receiver.try_recv().is_ok() {
            self.desktop_app_scene.send(Command::Cancel);
            context.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// The overlay covers the primary display, wherever it is in the root
    /// window. It cannot know the display before its first frame. Global
    /// points are measured from the primary display's top-left corner, like
    /// the screenshot's pixels, which the display's own pixels are, and
    /// which the root window's may not be (see `PrimaryDisplayInRootWindow`).
    fn overlay_geometry(&mut self, context: &Context, ui: &Ui) -> OverlayGeometry {
        let (overlay_rect, native_pixels_per_point) =
            context.input(|input| (input.viewport().inner_rect, input.viewport().native_pixels_per_point));
        let overlay_rect = overlay_rect.unwrap_or(Rect::from_min_size(Pos2::ZERO, ui.max_rect().size()));
        let native_pixels_per_point = native_pixels_per_point.unwrap_or(1.0);
        match PrimaryDisplayInRootWindow::find(&mut self.randr_monitors, self.gnome_displays.as_ref()) {
            Ok(primary_display_in_root_window) => {
                self.primary_display_in_root_window = Some(primary_display_in_root_window);
            }
            Err(problem) => eprintln!("cyrano: the overlay: {problem}"),
        }
        let (primary_display_rect, root_pixels_per_display_pixel, root_pixels_per_logical_pixel) = match self
            .primary_display_in_root_window
        {
            Some(PrimaryDisplayInRootWindow { rect, root_pixels_per_display_pixel, root_pixels_per_logical_pixel }) => {
                (
                    Rect::from_min_max(
                        (rect.min.to_vec2() / native_pixels_per_point).to_pos2(),
                        (rect.max.to_vec2() / native_pixels_per_point).to_pos2(),
                    ),
                    root_pixels_per_display_pixel,
                    root_pixels_per_logical_pixel,
                )
            }
            None => (overlay_rect, 1.0, 1.0),
        };
        let overlay_size = overlay_size(
            self.display_server,
            primary_display_rect.size(),
            root_pixels_per_logical_pixel,
            native_pixels_per_point,
        );
        let primary_display_changed = self.primary_display_rect != Some(primary_display_rect);
        if primary_display_changed
            || std::mem::take(&mut self.overlay_shortened)
            || (overlay_rect.size() - overlay_size).length() > 1.0
        {
            context.send_viewport_cmd(ViewportCommand::OuterPosition(primary_display_rect.min));
            context.send_viewport_cmd(ViewportCommand::InnerSize(overlay_size));
        }
        self.primary_display_rect = Some(primary_display_rect);
        let overlay_origin = overlay_rect.min - primary_display_rect.min.to_vec2();
        OverlayGeometry {
            // Without the overlay's logical pixel below the display under
            // Wayland.
            screen: Rect::from_min_size(Pos2::ZERO, overlay_rect.size().min(primary_display_rect.size())),
            origin: overlay_origin,
            screen_mapping: ScreenMapping {
                overlay_origin,
                display_pixels_per_point: native_pixels_per_point / root_pixels_per_display_pixel,
            },
        }
    }

    /// Under Wayland, Mutter finds the window under a pointer that stands
    /// still only after a change of the windows' layout: without one, a
    /// press where the pointer stood before the overlay began to catch clicks
    /// reaches the window beneath. Without this, the test
    /// `a_press_on_the_dimmed_overlay_under_a_pointer_still_since_before_the_look_tells_to_wait`
    /// saw no command at its press in each of six runs, three on GNOME 50 and
    /// three on 51, and it passes with it. By Mutter's source, Mutter also
    /// takes an X window's new input region only at the window's next commit
    /// after it has read the change; no test shows that alone, though without
    /// this a click after a move of the pointer, in
    /// `a_click_on_the_dimmed_overlay_while_looking_tells_to_wait_and_reaches_no_window_beneath`,
    /// reached the window beneath in three of ten runs. The overlay one point
    /// short for one frame, and back at the next, changes the layout and
    /// commits: measured, it is short for 40 to 70 ms. Short of the display,
    /// not of its usual size, a logical pixel taller (see `overlay_size`): a
    /// point short of that can be as large as the display, and GNOME Shell
    /// would hide its top bar for the frame.
    fn apply_new_input_region(&mut self, context: &Context) {
        if self.display_server == DisplayServer::Wayland
            && let Some(primary_display_rect) = self.primary_display_rect
        {
            context.send_viewport_cmd(ViewportCommand::InnerSize(primary_display_rect.size() - vec2(0.0, 1.0)));
            self.overlay_shortened = true;
            context.request_repaint();
        }
    }

    fn show_panel(&mut self, context: &Context, panel_showing: &PanelShowing, overlay_geometry: &OverlayGeometry) {
        let window_rect = panel_showing.staging.window_rect();
        // The window's position is in the root window's points.
        let primary_display_origin = self.primary_display_rect.map_or(Pos2::ZERO, |rect| rect.min);
        let builder = ViewportBuilder::default()
            .with_title(self.user_interface_text.panel_title)
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_has_shadow(false)
            .with_inner_size(window_rect.size())
            .with_position(primary_display_origin + overlay_geometry.origin.to_vec2() + window_rect.min.to_vec2());
        let builder = above_every_window(builder, self.display_server);
        context.show_viewport_immediate(ViewportId::from_hash_of("panel"), builder, |ui, _viewport_class| {
            self.desktop_app_scene.paint_panel_frame(ui, panel_showing, overlay_geometry);
        });
    }
}

impl eframe::App for EframeApp {
    fn clear_color(&self, _visuals: &eframe::egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    /// Runs before every frame, and in place of the frames that eframe skips:
    /// quitting and a new configuration then still work.
    fn logic(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        self.frame_watchdog.get_or_insert_with(|| FrameWatchdog::start(context)).beat_logic();
        self.end_when_asked(context);
        if let Some(user_interface_text) = self.tray_icon_and_shortcut.apply_new_configuration() {
            self.desktop_app_scene.change_text(user_interface_text);
            self.user_interface_text = user_interface_text;
        }
        self.overlay_visibility.keep_overlay_drawn(context, self.desktop_app_scene.shows_anything());
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        if let Some(frame_watchdog) = &self.frame_watchdog {
            frame_watchdog.beat_frame();
        }
        let context = ui.ctx().clone();
        let overlay_geometry = self.overlay_geometry(&context, ui);
        let overlay_frame = self.desktop_app_scene.paint_overlay_frame(ui, &overlay_geometry);
        if overlay_frame.catches_clicks != self.overlay_catches_clicks {
            context.send_viewport_cmd(ViewportCommand::MousePassthrough(!overlay_frame.catches_clicks));
            self.overlay_catches_clicks = overlay_frame.catches_clicks;
            self.apply_new_input_region(&context);
        }
        if let Some(managed_windows) = &mut self.managed_windows {
            let shows_anything = self.desktop_app_scene.shows_anything();
            managed_windows.ask_window_manager(&context, frame, (self.overlay_catches_clicks, shows_anything));
        }
        // Not showing the viewport closes the panel's window.
        if let Some(panel_showing) = &overlay_frame.panel_showing {
            self.show_panel(&context, panel_showing, &overlay_geometry);
        }
    }
}
