use cyrano_theme::{RAISED, SECONDARY_TEXT, TEXT, Typeface, YELLOW, YELLOW_SELECTION};
use eframe::egui::{
    Align2, Color32, CornerRadius, CursorIcon, Rect, Role, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};

use crate::settings_app::SettingsApp;
use crate::settings_page::SettingsPage;
use crate::settings_theme::{BODY_SIZE, DETAIL_SIZE, NAME_SIZE, OUTLINE_WIDTH};
use crate::sidebar_logo::SIDEBAR_LOGO_SIZE;
use crate::text::SettingsText;
use crate::widgets::focus_ring;

/// The design system's sidebar row.
const ROW_HEIGHT: f32 = 44.0;
const ROW_RADIUS: u8 = 12;
const ROW_PADDING: f32 = 12.0;
const ICON_SIZE: f32 = 20.0;
const ICON_GAP: f32 = 10.0;
/// Between two rows.
const ROW_SPACING: f32 = 6.0;

impl SettingsApp {
    /// The window's name and the desktop app's version, and a row for each
    /// page, which a click selects.
    pub(crate) fn sidebar(&mut self, ui: &mut Ui, text: &SettingsText) {
        let clicked_page = sidebar_contents(ui, &self.sidebar_logo, &self.pages(), self.selected_page, text);
        if let Some(page) = clicked_page
            && page != self.selected_page
        {
            self.selected_page = page;
            self.read_memory_again();
        }
    }

    /// The pages the window has: the permissions page only where there are
    /// permissions to grant.
    fn pages(&self) -> Vec<SettingsPage> {
        SettingsPage::ALL
            .into_iter()
            .filter(|page| *page != SettingsPage::Permissions || self.permissions.is_some())
            .collect()
    }
}

/// The window's name and the desktop app's version, and a row for each of
/// `pages`, that of `selected_page` selected. Returns the page whose row was
/// clicked.
fn sidebar_contents(
    ui: &mut Ui,
    sidebar_logo: &TextureHandle,
    pages: &[SettingsPage],
    selected_page: SettingsPage,
    text: &SettingsText,
) -> Option<SettingsPage> {
    // The settings window is built with the desktop app, at its version.
    let version_text = text.sidebar_version_template.replace("{version}", env!("CARGO_PKG_VERSION"));
    header(ui, sidebar_logo, &version_text);
    ui.add_space(28.0);
    ui.spacing_mut().item_spacing.y = ROW_SPACING;
    let mut clicked_page = None;
    for &page in pages {
        if sidebar_row(ui, page, page.title(text), page == selected_page) {
            clicked_page = Some(page);
        }
    }
    clicked_page
}

fn header(ui: &mut Ui, sidebar_logo: &TextureHandle, subtitle: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), SIDEBAR_LOGO_SIZE), Sense::hover());
    let painter = ui.painter();
    let logo_rect = Rect::from_center_size(
        pos2(rect.left() + 8.0 + SIDEBAR_LOGO_SIZE / 2.0, rect.center().y),
        Vec2::splat(SIDEBAR_LOGO_SIZE),
    );
    let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    painter.image(sidebar_logo.id(), logo_rect, whole_texture, Color32::WHITE);
    let text_left = logo_rect.right() + 12.0;
    painter.text(
        pos2(text_left, rect.center().y + 1.0),
        Align2::LEFT_BOTTOM,
        "Cyrano",
        Typeface::bold(NAME_SIZE),
        TEXT,
    );
    painter.text(
        pos2(text_left, rect.center().y + 2.0),
        Align2::LEFT_TOP,
        subtitle,
        Typeface::regular(DETAIL_SIZE),
        SECONDARY_TEXT,
    );
}

/// The design system's sidebar row, which returns whether it was clicked.
/// Selected, it has the yellow border on the yellow selection, and stays so
/// under the pointer; otherwise the pointer gives it the raised fill. The
/// keyboard focus is the ring outside it.
fn sidebar_row(ui: &mut Ui, page: SettingsPage, title: &str, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let corner_radius = CornerRadius::same(ROW_RADIUS);
    if response.has_focus() {
        focus_ring(ui.painter(), rect, ROW_RADIUS);
    }
    let painter = ui.painter();
    if selected {
        painter.rect(rect, corner_radius, YELLOW_SELECTION, Stroke::new(OUTLINE_WIDTH, YELLOW), StrokeKind::Inside);
    } else if response.hovered() {
        painter.rect_filled(rect, corner_radius, RAISED);
    }
    let icon_rect = Rect::from_center_size(
        pos2(rect.left() + ROW_PADDING + ICON_SIZE / 2.0, rect.center().y),
        Vec2::splat(ICON_SIZE),
    );
    page.icon().paint(painter, icon_rect, TEXT, 2.2);
    // A title too long for one line, as some Lithuanian ones, takes two.
    let title_left = icon_rect.right() + ICON_GAP;
    let title_galley =
        painter.layout(title.to_string(), Typeface::regular(BODY_SIZE), TEXT, rect.right() - ROW_PADDING - title_left);
    let title_position = pos2(title_left, rect.center().y - title_galley.size().y / 2.0);
    painter.galley(title_position, title_galley, TEXT);
    response.clicked()
}

#[cfg(test)]
mod tests {
    use cyrano_configuration::Language;
    use eframe::egui::{
        Context, Event, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, ViewportCommand, ViewportId, pos2, vec2,
    };

    use super::*;
    use crate::sidebar_logo::sidebar_logo;
    use crate::window_chrome::window_drag_area::window_drag_area;

    /// The window's sidebar, every page in it, the first selected, over a
    /// drag area that covers the window, as the settings window has it.
    struct SidebarWindow {
        context: Context,
        sidebar_logo: TextureHandle,
    }

    /// What one frame of the sidebar window gave.
    struct SidebarFrame {
        viewport_commands: Vec<ViewportCommand>,
        clicked_page: Option<SettingsPage>,
        /// Where the header and the rows lie.
        contents_rect: Rect,
    }

    impl SidebarWindow {
        fn new() -> SidebarWindow {
            let context = Context::default();
            let sidebar_logo = sidebar_logo(&context);
            SidebarWindow { context, sidebar_logo }
        }

        /// Runs a frame at `time`, in seconds, with `events`.
        fn frame(&self, time: f64, events: Vec<Event>) -> SidebarFrame {
            let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 700.0));
            let raw_input =
                RawInput { screen_rect: Some(window_rect), time: Some(time), events, ..RawInput::default() };
            let mut clicked_page = None;
            let mut contents_rect = Rect::NOTHING;
            let mut full_output = self.context.run_ui(raw_input, |ui| {
                window_drag_area(ui, ui.max_rect(), Id::unique("sidebar_drag"));
                let text = SettingsText::of(Language::English);
                let contents = ui.scope(|ui| {
                    sidebar_contents(ui, &self.sidebar_logo, &SettingsPage::ALL, SettingsPage::default(), text)
                });
                clicked_page = contents.inner;
                contents_rect = contents.response.rect;
            });
            full_output.textures_delta.clear();
            let viewport_commands = full_output
                .viewport_output
                .get(&ViewportId::ROOT)
                .map(|viewport_output| viewport_output.commands.clone())
                .unwrap_or_default();
            SidebarFrame { viewport_commands, clicked_page, contents_rect }
        }
    }

    fn primary_button(position: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: position, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    /// The middle of the row before the last, from the bottom of the
    /// sidebar's contents, which the last row ends.
    fn middle_of_the_row_before_the_last(contents_rect: Rect) -> Pos2 {
        pos2(contents_rect.center().x, contents_rect.bottom() - ROW_HEIGHT - ROW_SPACING - ROW_HEIGHT / 2.0)
    }

    #[test]
    fn a_click_on_a_sidebar_row_selects_its_page() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let row_middle = middle_of_the_row_before_the_last(contents_rect);
        sidebar_window.frame(0.1, vec![Event::PointerMoved(row_middle)]);
        sidebar_window.frame(0.2, vec![primary_button(row_middle, true)]);
        let released_frame = sidebar_window.frame(0.3, vec![primary_button(row_middle, false)]);

        // Verify
        assert_eq!(released_frame.clicked_page, Some(SettingsPage::ALL[SettingsPage::ALL.len() - 2]));
    }

    #[test]
    fn a_click_on_a_sidebar_row_does_not_move_the_window() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let row_middle = middle_of_the_row_before_the_last(contents_rect);
        let frames = [
            sidebar_window.frame(0.1, vec![Event::PointerMoved(row_middle)]),
            sidebar_window.frame(0.2, vec![primary_button(row_middle, true)]),
            sidebar_window.frame(0.3, vec![primary_button(row_middle, false)]),
        ];

        // Verify
        assert!(frames.iter().all(|frame| !frame.viewport_commands.contains(&ViewportCommand::StartDrag)));
    }

    #[test]
    fn a_drag_from_the_empty_sidebar_below_the_rows_moves_the_window() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let below_the_rows = contents_rect.center_bottom() + vec2(0.0, 40.0);
        sidebar_window.frame(0.1, vec![Event::PointerMoved(below_the_rows)]);
        let pressed_frame = sidebar_window.frame(0.2, vec![primary_button(below_the_rows, true)]);

        // Verify
        assert!(pressed_frame.viewport_commands.contains(&ViewportCommand::StartDrag));
    }

    #[test]
    fn a_drag_from_the_sidebars_logo_moves_the_window() {
        // Setup SUT
        let sidebar_window = SidebarWindow::new();
        let contents_rect = sidebar_window.frame(0.0, Vec::new()).contents_rect;

        // Exercise
        let on_the_logo = contents_rect.left_top() + vec2(8.0 + SIDEBAR_LOGO_SIZE / 2.0, SIDEBAR_LOGO_SIZE / 2.0);
        sidebar_window.frame(0.1, vec![Event::PointerMoved(on_the_logo)]);
        let pressed_frame = sidebar_window.frame(0.2, vec![primary_button(on_the_logo, true)]);

        // Verify
        assert!(pressed_frame.viewport_commands.contains(&ViewportCommand::StartDrag));
    }
}
