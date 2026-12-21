use std::sync::Arc;

use cyrano_configuration::Language;
use cyrano_theme::{RAISED, SECONDARY_TEXT, SURFACE, TEXT, Typeface, YELLOW, YELLOW_SELECTION};
use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Frame, Galley, Id, Margin, Popup, PopupCloseBehavior, Rect,
    RectAlign, Role, Sense, SetOpenCommand, Shadow, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use crate::provider_options::guidance_model::benchmarked_model::BenchmarkedModel;
use crate::settings_theme::{BODY_SIZE, CONTROL_RADIUS, DETAIL_SIZE, OUTLINE_WIDTH};
use crate::text::ProviderOptionsText;
use crate::widgets::focus_ring;

/// Between the field and the menu.
const MENU_GAP: f32 = 6.0;
const MENU_PADDING: i8 = 6;
const MENU_OUTLINE_WIDTH: f32 = 1.0;
/// Between one row of the menu and the next.
const ROW_GAP: f32 = 2.0;
const ROW_MIN_HEIGHT: f32 = 44.0;
const ROW_RADIUS: u8 = 8;
/// Between a row's edges and its contents.
const ROW_HORIZONTAL_PADDING: f32 = 12.0;
const ROW_VERTICAL_PADDING: f32 = 8.0;
/// Above and below the columns' titles.
const TITLE_TOP_PADDING: f32 = 6.0;
const TITLE_BOTTOM_PADDING: f32 = 4.0;
/// Between the columns.
const COLUMN_GAP: f32 = 12.0;
/// The least widths of the correctness, the time and the cost, as the
/// canvas draws them: wider where a title or a figure needs it.
const FIGURE_COLUMN_MIN_WIDTHS: [f32; 3] = [96.0, 96.0, 120.0];

/// The menu of `benchmarked_models`, best overall score first, with their
/// correctness, time and cost in `language`, the best of each in yellow
/// bold, under `anchor_rect`, as wide as it, or above it where there is no
/// room below. It opens and closes as `menu_button_clicked` says, and closes
/// at any click, at Escape and at a pick, with the pointer or the keyboard.
/// `effective_model` has the chosen look of a tile; picking a model chooses
/// it, and picking `default_model` empties the field.
#[expect(clippy::too_many_arguments, reason = "the row's model, its default, and what the menu shows")]
pub(crate) fn model_menu(
    ui: &Ui,
    menu_id: Id,
    anchor_rect: Rect,
    menu_button_clicked: bool,
    model: &mut Option<String>,
    default_model: &str,
    effective_model: &str,
    benchmarked_models: &[BenchmarkedModel],
    provider_options_text: &ProviderOptionsText,
    language: Language,
) {
    let menu_frame = Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(MENU_OUTLINE_WIDTH, RAISED))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .inner_margin(Margin::same(MENU_PADDING))
        .shadow(Shadow { offset: [0, 16], blur: 40, spread: 0, color: Color32::from_black_alpha(140) });
    let content_width = anchor_rect.width() - 2.0 * (f32::from(MENU_PADDING) + MENU_OUTLINE_WIDTH);
    Popup::new(menu_id, ui.ctx().clone(), anchor_rect, ui.layer_id())
        .open_memory(menu_button_clicked.then_some(SetOpenCommand::Toggle))
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .align(RectAlign::BOTTOM_START)
        .align_alternatives(&[RectAlign::TOP_START])
        .gap(MENU_GAP)
        .width(anchor_rect.width())
        .frame(menu_frame)
        .show(|ui| {
            ui.set_width(content_width);
            ui.spacing_mut().item_spacing.y = ROW_GAP;
            let titles = [
                provider_options_text.correctness_column,
                provider_options_text.time_column,
                provider_options_text.cost_column,
            ];
            let column_widths = figure_column_widths(ui, &titles, benchmarked_models, language);
            column_titles(ui, content_width, &titles, column_widths);
            for benchmarked_model in benchmarked_models {
                let chosen = benchmarked_model.id == effective_model;
                if model_item(ui, benchmarked_model, chosen, content_width, column_widths, language) {
                    *model = (benchmarked_model.id != default_model).then(|| benchmarked_model.id.clone());
                    // The popup closes by itself only at a click of the
                    // pointer: a pick with the keyboard closes it here.
                    ui.close();
                }
            }
        });
}

/// The widths of the figures' columns: at least the canvas's, and as wide as
/// their titles and their widest figure, bold.
fn figure_column_widths(
    ui: &Ui,
    titles: &[&str; 3],
    benchmarked_models: &[BenchmarkedModel],
    language: Language,
) -> [f32; 3] {
    let text_width =
        |text: &str, font_id: FontId| ui.painter().layout_no_wrap(text.to_string(), font_id, TEXT).size().x;
    std::array::from_fn(|column| {
        let widest_figure = benchmarked_models
            .iter()
            .map(|benchmarked_model| {
                text_width(&figures(benchmarked_model, language)[column].0, Typeface::bold(BODY_SIZE))
            })
            .fold(0.0, f32::max);
        FIGURE_COLUMN_MIN_WIDTHS[column]
            .max(text_width(titles[column], Typeface::regular(DETAIL_SIZE)))
            .max(widest_figure)
    })
}

/// The correctness, time and cost of `benchmarked_model` in `language`, and
/// whether each is the best of its provider's models.
fn figures(benchmarked_model: &BenchmarkedModel, language: Language) -> [(String, bool); 3] {
    let model_figures = benchmarked_model.figures.of(language);
    let best = &benchmarked_model.best;
    [
        (model_figures.correctness.clone(), best.correctness),
        (model_figures.time.clone(), best.time),
        (model_figures.cost.clone(), best.cost),
    ]
}

/// The right edges of the figures' columns in a row from `left` to `right`.
fn column_rights(right: f32, column_widths: [f32; 3]) -> [f32; 3] {
    let cost_right = right - ROW_HORIZONTAL_PADDING;
    let time_right = cost_right - column_widths[2] - COLUMN_GAP;
    let correctness_right = time_right - column_widths[1] - COLUMN_GAP;
    [correctness_right, time_right, cost_right]
}

/// The titles of the figures, over their columns, in the secondary text's
/// grey.
fn column_titles(ui: &mut Ui, width: f32, titles: &[&str; 3], column_widths: [f32; 3]) {
    let title_height = Typeface::line_height(DETAIL_SIZE);
    let (rect, _) =
        ui.allocate_exact_size(vec2(width, TITLE_TOP_PADDING + title_height + TITLE_BOTTOM_PADDING), Sense::hover());
    for (title, column_right) in titles.iter().zip(column_rights(rect.right(), column_widths)) {
        let galley = ui.painter().layout_no_wrap(title.to_string(), Typeface::regular(DETAIL_SIZE), SECONDARY_TEXT);
        let title_top = rect.top() + TITLE_TOP_PADDING + (title_height - galley.size().y) / 2.0;
        ui.painter().galley(pos2(column_right - galley.size().x, title_top), galley, SECONDARY_TEXT);
    }
}

/// One model of the menu: its name, bold, and its figures, the best in
/// yellow bold. Chosen, it has the yellow border on the yellow selection;
/// otherwise the pointer gives it the raised fill. Returns whether it was
/// picked.
fn model_item(
    ui: &mut Ui,
    benchmarked_model: &BenchmarkedModel,
    chosen: bool,
    width: f32,
    column_widths: [f32; 3],
    language: Language,
) -> bool {
    let figures_width = column_widths.iter().sum::<f32>() + COLUMN_GAP * 3.0;
    let name_width = (width - 2.0 * ROW_HORIZONTAL_PADDING - figures_width).max(0.0);
    let name_galley = wrapped_galley(ui, &benchmarked_model.name, Typeface::bold(BODY_SIZE), name_width);
    let row_height = (name_galley.size().y + 2.0 * ROW_VERTICAL_PADDING).max(ROW_MIN_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(vec2(width, row_height), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, chosen, &benchmarked_model.name));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.has_focus() {
        focus_ring(ui.painter(), rect, ROW_RADIUS);
    }
    let painter = ui.painter();
    let (fill, outline) = match (chosen, response.hovered()) {
        (true, _) => (YELLOW_SELECTION, Stroke::new(OUTLINE_WIDTH, YELLOW)),
        (false, true) => (RAISED, Stroke::NONE),
        (false, false) => (Color32::TRANSPARENT, Stroke::NONE),
    };
    painter.rect(rect, CornerRadius::same(ROW_RADIUS), fill, outline, StrokeKind::Inside);
    let name_top = rect.center().y - name_galley.size().y / 2.0;
    painter.galley(pos2(rect.left() + ROW_HORIZONTAL_PADDING, name_top), name_galley, TEXT);
    for ((figure, best), column_right) in
        figures(benchmarked_model, language).into_iter().zip(column_rights(rect.right(), column_widths))
    {
        let (font_id, colour) =
            if best { (Typeface::bold(BODY_SIZE), YELLOW) } else { (Typeface::regular(BODY_SIZE), TEXT) };
        let galley = painter.layout_no_wrap(figure, font_id, colour);
        let figure_top = rect.center().y - galley.size().y / 2.0;
        painter.galley(pos2(column_right - galley.size().x, figure_top), galley, colour);
    }
    response.clicked()
}

/// `text` in `font_id`, wrapped at `width`.
fn wrapped_galley(ui: &Ui, text: &str, font_id: FontId, width: f32) -> Arc<Galley> {
    let mut layout_job = LayoutJob::simple(text.to_string(), font_id, TEXT, width);
    layout_job.halign = Align::LEFT;
    ui.painter().layout_job(layout_job)
}
