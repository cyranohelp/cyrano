use std::sync::mpsc::Receiver;

use cyrano_ai_support_session::{Command, Phase, PublishedState};
use eframe::egui::{Context, Pos2, Rect, Ui, Vec2, ViewportBuilder, ViewportCommand, ViewportId};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowDisplayAffinity, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};

use crate::desktop_app_scene::{DesktopAppScene, PanelShowing};
use crate::overlay::ScreenMapping;
use crate::overlay_geometry::OverlayGeometry;
use crate::text::UserInterfaceText;
use crate::tray_icon_and_shortcut::TrayIconAndShortcut;
use crate::win32_host::adapt_eframe_window::adapt_eframe_window;
use crate::win32_host::primary_display_rect::primary_display_rect;
use crate::win32_host::topmost_keeper::TopmostKeeper;
use crate::win32_host::windows_of_class::windows_of_class;

/// The windows through eframe on Windows: the overlay is the root viewport,
/// the panel an immediate viewport created after it, so that it stays above
/// the overlay. The panel's window exists only while the panel shows, and
/// while it fades out. Each window, as soon as it exists, is adapted to the
/// desktop app (see `adapt_eframe_window`), and left out of screen captures
/// but during a remote support session, whose video shows the helper the
/// screen as the user sees it: the guidance model's screenshots never show
/// them, and the desktop app need not hide before a look.
///
/// The overlay covers the primary display but for its last row of pixels:
/// Windows takes a window that is always on top and covers the display
/// whole, even a transparent one that lets clicks through, for a full-screen
/// application, which hides the taskbar and holds back notifications.
pub(crate) struct Win32App {
    desktop_app_scene: DesktopAppScene,
    published_state: PublishedState,
    /// The overlay's window, of whose class the panel's is too.
    overlay_window: HWND,
    quit_receiver: Receiver<()>,
    overlay_catches_clicks: bool,
    /// The primary display's rectangle in points, which the overlay covers
    /// while it draws; `None` before the first frame.
    primary_display_rect: Option<Rect>,
    /// Keeps the windows topmost, while the desktop app shows anything.
    topmost_keeper: Option<TopmostKeeper>,
    tray_icon_and_shortcut: TrayIconAndShortcut,
    user_interface_text: &'static UserInterfaceText,
}

impl Win32App {
    pub(crate) fn new(
        desktop_app_scene: DesktopAppScene,
        published_state: PublishedState,
        overlay_window: HWND,
        quit_receiver: Receiver<()>,
        tray_icon_and_shortcut: TrayIconAndShortcut,
        user_interface_text: &'static UserInterfaceText,
    ) -> Self {
        Win32App {
            desktop_app_scene,
            published_state,
            overlay_window,
            quit_receiver,
            overlay_catches_clicks: false,
            primary_display_rect: None,
            topmost_keeper: None,
            tray_icon_and_shortcut,
            user_interface_text,
        }
    }

    /// Ends the user interface when the tray menu asked to.
    fn end_when_asked(&mut self, context: &Context) {
        if self.quit_receiver.try_recv().is_ok() {
            self.desktop_app_scene.send(Command::Cancel);
            context.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// The overlay draws as if it covered the whole primary display, its last
    /// row of pixels too, which it leaves out. It cannot know the display's
    /// scale before its first frame. Global points are measured from the
    /// primary display's top-left corner, like the screenshot's pixels.
    fn overlay_geometry(&mut self, overlay_rect: Rect, pixels_per_point: f32) -> OverlayGeometry {
        let primary_display_rect = match primary_display_rect() {
            Ok(rect_in_pixels) => Rect::from_min_max(
                (rect_in_pixels.min.to_vec2() / pixels_per_point).to_pos2(),
                (rect_in_pixels.max.to_vec2() / pixels_per_point).to_pos2(),
            ),
            Err(problem) => {
                eprintln!("cyrano: the overlay: {problem}");
                self.primary_display_rect.unwrap_or(overlay_rect)
            }
        };
        self.primary_display_rect = Some(primary_display_rect);
        let overlay_origin = overlay_rect.min - primary_display_rect.min.to_vec2();
        OverlayGeometry {
            screen: Rect::from_min_size(Pos2::ZERO, primary_display_rect.size()),
            origin: overlay_origin,
            screen_mapping: ScreenMapping { overlay_origin, display_pixels_per_point: pixels_per_point },
        }
    }

    /// Covers the primary display with the overlay, but for its last row of
    /// pixels: with that row, Windows hides the taskbar, which the
    /// screenshots would then lack, with the targets in it.
    fn place_overlay(&self, context: &Context, overlay_rect: Rect, pixels_per_point: f32) {
        let Some(primary_display_rect) = self.primary_display_rect else {
            return;
        };
        let pixel = 1.0 / pixels_per_point;
        let placed_rect =
            Rect::from_min_size(primary_display_rect.min, primary_display_rect.size() - Vec2::new(0.0, pixel));
        // Half a pixel either way is the rounding of the window's points.
        let tolerance = 0.5 / pixels_per_point;
        if (overlay_rect.min - placed_rect.min).length() > tolerance
            || (overlay_rect.size() - placed_rect.size()).length() > tolerance
        {
            context.send_viewport_cmd(ViewportCommand::OuterPosition(placed_rect.min));
            context.send_viewport_cmd(ViewportCommand::InnerSize(placed_rect.size()));
        }
    }

    fn show_panel(&mut self, context: &Context, panel_showing: &PanelShowing, overlay_geometry: &OverlayGeometry) {
        let window_rect = panel_showing.staging.window_rect();
        let primary_display_origin = self.primary_display_rect.map_or(Pos2::ZERO, |rect| rect.min);
        let builder = ViewportBuilder::default()
            .with_title(self.user_interface_text.panel_title)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_inner_size(window_rect.size())
            .with_position(primary_display_origin + overlay_geometry.origin.to_vec2() + window_rect.min.to_vec2());
        context.show_viewport_immediate(ViewportId::from_hash_of("panel"), builder, |ui, _viewport_class| {
            // The panel's window is new at its first frame, and not yet shown.
            self.set_up_windows();
            self.desktop_app_scene.paint_panel_frame(ui, panel_showing, overlay_geometry);
        });
    }

    /// Adapts each of the windows to the desktop app, and leaves it out of
    /// screen captures, or, during a remote support session, shows it there.
    fn set_up_windows(&self) {
        let shown_in_screen_captures =
            matches!(self.published_state.current().phase, Phase::RemoteSupportSession { .. });
        let display_affinity = if shown_in_screen_captures { WDA_NONE } else { WDA_EXCLUDEFROMCAPTURE };
        for window in windows_of_class(self.overlay_window) {
            adapt_eframe_window(window);
            let mut current_display_affinity = WDA_NONE;
            // SAFETY: plain query and change of this thread's window. Only
            // the process that made a window may change its affinity.
            unsafe {
                if GetWindowDisplayAffinity(window, &mut current_display_affinity) != 0
                    && current_display_affinity != display_affinity
                    && SetWindowDisplayAffinity(window, display_affinity) == 0
                {
                    eprintln!("cyrano: the windows' screen capture: {}", std::io::Error::last_os_error());
                }
            }
        }
    }
}

impl eframe::App for Win32App {
    fn clear_color(&self, _visuals: &eframe::egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    /// Runs before every frame, and in place of the frames that eframe skips:
    /// quitting and a new configuration then still work.
    fn logic(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        self.end_when_asked(context);
        if let Some(user_interface_text) = self.tray_icon_and_shortcut.apply_new_configuration() {
            self.desktop_app_scene.change_text(user_interface_text);
            self.user_interface_text = user_interface_text;
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let context = ui.ctx().clone();
        let (overlay_rect, pixels_per_point) =
            context.input(|input| (input.viewport().inner_rect, input.viewport().native_pixels_per_point));
        let overlay_rect = overlay_rect.unwrap_or(Rect::from_min_size(Pos2::ZERO, ui.max_rect().size()));
        let pixels_per_point = pixels_per_point.unwrap_or(1.0);
        let overlay_geometry = self.overlay_geometry(overlay_rect, pixels_per_point);
        let overlay_frame = self.desktop_app_scene.paint_overlay_frame(ui, &overlay_geometry);
        self.place_overlay(&context, overlay_rect, pixels_per_point);
        if overlay_frame.catches_clicks != self.overlay_catches_clicks {
            context.send_viewport_cmd(ViewportCommand::MousePassthrough(!overlay_frame.catches_clicks));
            self.overlay_catches_clicks = overlay_frame.catches_clicks;
        }
        // The overlay's window is new at the first frame, and shown after it.
        self.set_up_windows();
        // Not showing the viewport closes the panel's window.
        if let Some(panel_showing) = &overlay_frame.panel_showing {
            self.show_panel(&context, panel_showing, &overlay_geometry);
        }
        if !self.desktop_app_scene.shows_anything() {
            self.topmost_keeper = None;
        } else if self.topmost_keeper.is_none() {
            self.topmost_keeper = Some(TopmostKeeper::start(self.overlay_window));
        }
    }
}
