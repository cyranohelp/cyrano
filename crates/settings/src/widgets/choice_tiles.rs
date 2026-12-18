use cyrano_theme::{INK, OUTLINE, RAISED, SURFACE, TEXT, Typeface, YELLOW, YELLOW_SELECTION};
use std::sync::Arc;

use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align, CornerRadius, CursorIcon, Galley, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::settings_theme::{BODY_SIZE, CONTROL_HEIGHT, CONTROL_RADIUS, OUTLINE_WIDTH};
use crate::widgets::focus_ring::focus_ring;

/// How a row of choice tiles looks: the providers' and the shortcut modes',
/// with a radio button, or the memory period's, without. Every tile is the
/// design system's, as tall as a field.
pub(crate) struct TileLook {
    pub(crate) bold: bool,
    pub(crate) radio_button: bool,
    /// Centres the radio button and the name together; otherwise they start
    /// at the tile's left, the name wrapping beside the radio button.
    pub(crate) centred: bool,
}

const RADIO_DIAMETER: f32 = 20.0;
const RADIO_GAP: f32 = 10.0;
/// Between the outline and the contents, at the left and at the right.
const INNER_PADDING: f32 = 16.0;
/// The least room between the outline and a centred name, which wraps
/// across nearly the whole tile, as the canvas's memory period tiles pad
/// theirs: a word wider than the room left would break in the middle, as a
/// long one, such as Lithuanian "Niekada", may in a quarter of the field.
const CENTRED_PADDING: f32 = 8.0;
/// Between one tile and the next.
const TILE_GAP: f32 = 12.0;
/// The least space above and below a name that wraps over more lines than
/// the tile's height holds.
const VERTICAL_PADDING: f32 = 10.0;

/// One of a closed set of values, as a row of tiles across the field's
/// width, the chosen one with a yellow border on the yellow selection.
/// `None` means the default, which `all` lists like any other value.
/// Choosing the value of `saved_value` again restores `saved_value` itself,
/// `None` included, so that the form has no change to save and the file
/// keeps following the default.
pub(crate) fn choice_tiles<Choice: Copy + Default + PartialEq>(
    ui: &mut Ui,
    value: &mut Option<Choice>,
    saved_value: Option<Choice>,
    all: &[Choice],
    name: impl Fn(Choice) -> String,
    tile_look: &TileLook,
) {
    let current_choice = value.unwrap_or_default();
    let count = all.len() as f32;
    let tile_width = (ui.available_width() - TILE_GAP * (count - 1.0)) / count;
    // Every tile of the row is as tall as the longest name needs, at least
    // as a field.
    let tile_height = all
        .iter()
        .map(|choice| name_galley(ui, &name(*choice), tile_width, tile_look).size().y + 2.0 * VERTICAL_PADDING)
        .fold(CONTROL_HEIGHT, f32::max);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = TILE_GAP;
        for choice in all {
            let chosen = *choice == current_choice;
            let tile_size = vec2(tile_width, tile_height);
            if choice_tile(ui, &name(*choice), chosen, tile_size, tile_look) && !chosen {
                *value = if *choice == saved_value.unwrap_or_default() { saved_value } else { Some(*choice) };
            }
        }
    });
}

/// Returns whether the tile was clicked. Chosen, it has the yellow border
/// and the yellow selection, and stays so under the pointer; otherwise the
/// pointer gives it the raised fill and the outline's border. The keyboard
/// focus is the ring outside it, so that it never looks chosen.
fn choice_tile(ui: &mut Ui, name: &str, chosen: bool, tile_size: Vec2, tile_look: &TileLook) -> bool {
    let (rect, response) = ui.allocate_exact_size(tile_size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, chosen, name));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let (fill, outline) = match (chosen, response.hovered()) {
        (true, _) => (YELLOW_SELECTION, YELLOW),
        (false, true) => (RAISED, OUTLINE),
        (false, false) => (SURFACE, RAISED),
    };
    let radio_width = if tile_look.radio_button { RADIO_DIAMETER + RADIO_GAP } else { 0.0 };
    let galley = name_galley(ui, name, tile_size.x, tile_look);
    if response.has_focus() {
        focus_ring(ui.painter(), rect, CONTROL_RADIUS);
    }
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(CONTROL_RADIUS),
        fill,
        Stroke::new(OUTLINE_WIDTH, outline),
        StrokeKind::Inside,
    );
    let name_width = galley.size().x;
    let (radio_left, name_x) = if tile_look.centred {
        let content_left = rect.center().x - (radio_width + name_width) / 2.0;
        (content_left, content_left + radio_width + name_width / 2.0)
    } else {
        let content_left = rect.left() + INNER_PADDING;
        (content_left, content_left + radio_width)
    };
    if tile_look.radio_button {
        let radio_centre = pos2(radio_left + RADIO_DIAMETER / 2.0, rect.center().y);
        if chosen {
            painter.circle_filled(radio_centre, RADIO_DIAMETER / 2.0, YELLOW);
            painter.circle_filled(radio_centre, RADIO_DIAMETER / 5.0, INK);
        } else {
            painter.circle_stroke(radio_centre, RADIO_DIAMETER / 2.0 - 1.0, Stroke::new(OUTLINE_WIDTH, OUTLINE));
        }
    }
    painter.galley(pos2(name_x, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    response.clicked()
}

/// The name of a tile `width` wide, wrapped beside its radio button.
fn name_galley(ui: &Ui, name: &str, width: f32, tile_look: &TileLook) -> Arc<Galley> {
    let font_id = if tile_look.bold { Typeface::bold(BODY_SIZE) } else { Typeface::regular(BODY_SIZE) };
    let radio_width = if tile_look.radio_button { RADIO_DIAMETER + RADIO_GAP } else { 0.0 };
    let padding = if tile_look.centred { CENTRED_PADDING } else { INNER_PADDING };
    let wrap_width = width - 2.0 * padding - radio_width;
    let mut layout_job = LayoutJob::simple(name.to_string(), font_id, TEXT, wrap_width);
    // A centred galley's rows are laid out around its position's x.
    layout_job.halign = if tile_look.centred { Align::Center } else { Align::LEFT };
    ui.painter().layout_job(layout_job)
}
