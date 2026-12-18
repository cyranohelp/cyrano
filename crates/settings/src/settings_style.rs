use cyrano_theme::{INK, OUTLINE, RAISED, RED, SECONDARY_TEXT, SURFACE, TEXT, YELLOW, YELLOW_SELECTION};
use eframe::egui::style::{CodeVisuals, ScrollStyle, Selection, TextCursorStyle, WidgetVisuals, Widgets};
use eframe::egui::{
    Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, Style, TextStyle, Visuals, vec2,
};

use crate::settings_theme::{BODY_SIZE, CONTROL_HEIGHT, CONTROL_RADIUS, OUTLINE_WIDTH, TITLE_SIZE};

/// egui's style with the design system's colours: every widget the window takes from
/// egui (text fields, combo boxes and their menus, the scroll bar) is drawn
/// in them, and none keeps egui's own grey and blue.
pub(crate) fn settings_style() -> Style {
    let text_styles = [
        (TextStyle::Small, FontId::new(BODY_SIZE, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(BODY_SIZE, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(BODY_SIZE, FontFamily::Proportional)),
        (TextStyle::Heading, FontId::new(TITLE_SIZE, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(14.0, FontFamily::Monospace)),
    ]
    .into();
    let mut style = Style { text_styles, visuals: visuals(), ..Style::default() };
    let spacing = &mut style.spacing;
    spacing.item_spacing = vec2(10.0, 10.0);
    spacing.button_padding = vec2(14.0, 8.0);
    spacing.interact_size = vec2(40.0, CONTROL_HEIGHT);
    spacing.menu_margin = Margin::same(6);
    spacing.combo_height = 360.0;
    spacing.icon_width = 20.0;
    spacing.icon_width_inner = 10.0;
    spacing.icon_spacing = 10.0;
    spacing.scroll = ScrollStyle { foreground_color: false, ..ScrollStyle::floating() };
    style
}

fn visuals() -> Visuals {
    let control = |fill: Color32, stroke: Stroke, text: Color32| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: stroke,
        corner_radius: CornerRadius::same(CONTROL_RADIUS),
        fg_stroke: Stroke::new(1.5, text),
        expansion: 0.0,
    };
    Visuals {
        dark_mode: true,
        override_text_color: None,
        weak_text_color: Some(OUTLINE),
        widgets: Widgets {
            // Labels and separators. The scroll bar's handle takes the fills
            // below.
            noninteractive: control(RAISED, Stroke::new(1.0, RAISED), SECONDARY_TEXT),
            // The design system's field: a raised border at rest, the
            // raised fill and the outline's border under the pointer, and
            // a yellow border with the focus.
            inactive: control(SURFACE, Stroke::new(OUTLINE_WIDTH, RAISED), TEXT),
            hovered: control(RAISED, Stroke::new(OUTLINE_WIDTH, OUTLINE), TEXT),
            active: control(RAISED, Stroke::new(OUTLINE_WIDTH, YELLOW), TEXT),
            open: control(SURFACE, Stroke::new(OUTLINE_WIDTH, YELLOW), TEXT),
        },
        // Also the outline of the focused text field, and the text of the
        // selected menu item.
        selection: Selection { bg_fill: YELLOW_SELECTION, stroke: Stroke::new(OUTLINE_WIDTH, YELLOW) },
        hyperlink_color: YELLOW,
        faint_bg_color: SURFACE,
        extreme_bg_color: INK,
        text_edit_bg_color: Some(SURFACE),
        code: CodeVisuals { bg_color: SURFACE, ..CodeVisuals::dark() },
        warn_fg_color: YELLOW,
        error_fg_color: RED,
        window_corner_radius: CornerRadius::same(CONTROL_RADIUS),
        window_shadow: Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(110) },
        window_fill: SURFACE,
        window_stroke: Stroke::new(1.0, RAISED),
        menu_corner_radius: CornerRadius::same(CONTROL_RADIUS),
        panel_fill: INK,
        popup_shadow: Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(110) },
        text_cursor: TextCursorStyle { stroke: Stroke::new(2.0, YELLOW), ..TextCursorStyle::default() },
        ..Visuals::dark()
    }
}
