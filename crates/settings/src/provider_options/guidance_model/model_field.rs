use cyrano_theme::{TEXT, YELLOW};
use eframe::egui::{CursorIcon, Id, Rect, Response, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, pos2};

use crate::provider_options::guidance_model::benchmarked_model::BenchmarkedModel;
use crate::settings_theme::{OUTLINE_WIDTH, SETTINGS_FIELD_LOOK};
use crate::text::TextFieldMenuText;
use crate::widgets::{focus_ring, single_line_edit_with_end_room, text_field_with_menu};

/// The menu's button, inside the field at its right, as the canvas draws
/// it: square, this far inside the field's outline.
const MENU_BUTTON_SIZE: f32 = 44.0;
const MENU_BUTTON_INSET: f32 = 4.0;
const MENU_BUTTON_RADIUS: u8 = 10;
/// The field's room at its right, which keeps its text clear of the button.
const MENU_BUTTON_ROOM: i8 = 56;
/// The menu's arrow, a triangle pointing down, or up while the menu is open.
const ARROW_HALF_WIDTH: f32 = 5.0;
const ARROW_HEIGHT: f32 = 6.0;

/// The guidance model's field and its menu's button, which `menu_open`
/// shows open. Blank means `default_model`. It shows the name of a model
/// that `benchmarked_models` lists, any other model as written, and the
/// default's name, or else its ID, as its hint while blank. While the user
/// writes in it, it keeps what they write: a benchmarked model's name, the
/// default's included, chooses that model. Returns the field's rectangle,
/// and the menu's button.
pub(crate) fn model_field(
    ui: &mut Ui,
    model: &mut Option<String>,
    default_model: &str,
    benchmarked_models: &[BenchmarkedModel],
    menu_open: bool,
    menu_button_label: &str,
    text_field_menu_text: &TextFieldMenuText,
) -> (Rect, Response) {
    let field_id = ui.make_persistent_id("guidance_model_field");
    let written_id = field_id.with("written");
    // What the user writes stays as written until the field loses the
    // focus, rather than turning into a model's name under the cursor.
    let field_had_focus = ui.memory(|memory| memory.has_focus(field_id));
    let mut written_model = field_had_focus
        .then(|| ui.data(|data| data.get_temp::<String>(written_id)))
        .flatten()
        .unwrap_or_else(|| shown_model(model.as_deref().unwrap_or_default(), benchmarked_models));
    let default_shown = shown_model(default_model, benchmarked_models);
    let field = ui
        .scope(|ui| {
            if menu_open {
                let widgets = &mut ui.visuals_mut().widgets;
                widgets.inactive.bg_stroke = Stroke::new(OUTLINE_WIDTH, YELLOW);
                widgets.hovered.bg_stroke = Stroke::new(OUTLINE_WIDTH, YELLOW);
            }
            let model_edit =
                single_line_edit_with_end_room(ui, &mut written_model, &SETTINGS_FIELD_LOOK, MENU_BUTTON_ROOM)
                    .id(field_id)
                    .hint_text(default_shown);
            text_field_with_menu(ui, model_edit, false, text_field_menu_text)
        })
        .inner;
    if field.changed() {
        *model = chosen_model(&written_model, default_model, benchmarked_models);
    }
    ui.data_mut(|data| data.insert_temp(written_id, written_model));
    let menu_button = menu_button(ui, field.rect, field_id, menu_open, menu_button_label);
    (field.rect, menu_button)
}

/// The button with the menu's arrow, inside `field_rect` at its right,
/// named `label`. Added after the field, it takes the clicks there.
fn menu_button(ui: &mut Ui, field_rect: Rect, field_id: Id, menu_open: bool, label: &str) -> Response {
    let button_rect = Rect::from_min_size(
        pos2(field_rect.right() - MENU_BUTTON_INSET - MENU_BUTTON_SIZE, field_rect.top() + MENU_BUTTON_INSET),
        Vec2::splat(MENU_BUTTON_SIZE),
    );
    let response = ui.interact(button_rect, field_id.with("menu_button"), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let response = response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(label);
    if response.has_focus() {
        focus_ring(ui.painter(), button_rect, MENU_BUTTON_RADIUS);
    }
    let centre = button_rect.center();
    let (base_y, tip_y) = if menu_open {
        (centre.y + ARROW_HEIGHT / 2.0, centre.y - ARROW_HEIGHT / 2.0)
    } else {
        (centre.y - ARROW_HEIGHT / 2.0, centre.y + ARROW_HEIGHT / 2.0)
    };
    let arrow = vec![
        pos2(centre.x - ARROW_HALF_WIDTH, base_y),
        pos2(centre.x + ARROW_HALF_WIDTH, base_y),
        pos2(centre.x, tip_y),
    ];
    ui.painter().add(Shape::convex_polygon(arrow, TEXT, Stroke::NONE));
    response
}

/// What the field shows of `model`: the name of a benchmarked model, and
/// any other model as written.
fn shown_model(model: &str, benchmarked_models: &[BenchmarkedModel]) -> String {
    benchmarked_models
        .iter()
        .find(|benchmarked_model| benchmarked_model.id == model.trim())
        .map_or_else(|| model.to_string(), |benchmarked_model| benchmarked_model.name.clone())
}

/// The model that `written_model` chooses: a benchmarked model by its name,
/// but none for the default's name, as picking the default from the menu
/// empties the field; none for a blank one, which the file leaves out; and
/// any other as written.
fn chosen_model(written_model: &str, default_model: &str, benchmarked_models: &[BenchmarkedModel]) -> Option<String> {
    match benchmarked_models.iter().find(|benchmarked_model| benchmarked_model.name == written_model.trim()) {
        Some(named_model) => (named_model.id != default_model).then(|| named_model.id.clone()),
        None => (!written_model.trim().is_empty()).then(|| written_model.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_benchmarked_model_shows_as_its_name() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let benchmarked_model: BenchmarkedModel = serde_json::from_value(json!({
            "id": "gpt-6.2-sol",
            "name": "GPT-6.2 Sol",
            "best": { "correctness": true, "time": true, "cost": true },
            "figures": {
                "de": figures, "en": figures, "es": figures, "fr": figures,
                "it": figures, "lt": figures, "pl": figures, "pt": figures,
            },
        }))
        .unwrap();

        // Exercise
        let shown = shown_model("gpt-6.2-sol", &[benchmarked_model]);

        // Verify
        assert_eq!(shown, "GPT-6.2 Sol");
    }

    #[test]
    fn a_model_that_is_not_benchmarked_shows_as_written() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let benchmarked_model: BenchmarkedModel = serde_json::from_value(json!({
            "id": "gpt-6.2-sol",
            "name": "GPT-6.2 Sol",
            "best": { "correctness": true, "time": true, "cost": true },
            "figures": {
                "de": figures, "en": figures, "es": figures, "fr": figures,
                "it": figures, "lt": figures, "pl": figures, "pt": figures,
            },
        }))
        .unwrap();

        // Exercise
        let shown = shown_model("gpt-6.1-terra-mini", &[benchmarked_model]);

        // Verify
        assert_eq!(shown, "gpt-6.1-terra-mini");
    }

    #[test]
    fn writing_a_benchmarked_models_name_chooses_its_id() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let benchmarked_model: BenchmarkedModel = serde_json::from_value(json!({
            "id": "gpt-6.2-sol",
            "name": "GPT-6.2 Sol",
            "best": { "correctness": true, "time": true, "cost": true },
            "figures": {
                "de": figures, "en": figures, "es": figures, "fr": figures,
                "it": figures, "lt": figures, "pl": figures, "pt": figures,
            },
        }))
        .unwrap();

        // Exercise
        let chosen = chosen_model("GPT-6.2 Sol", "gpt-6.1-terra", &[benchmarked_model]);

        // Verify
        assert_eq!(chosen.as_deref(), Some("gpt-6.2-sol"));
    }

    #[test]
    fn writing_the_default_models_name_chooses_the_default() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let benchmarked_model: BenchmarkedModel = serde_json::from_value(json!({
            "id": "gpt-6.1-terra",
            "name": "GPT-6.1 Terra",
            "best": { "correctness": true, "time": true, "cost": true },
            "figures": {
                "de": figures, "en": figures, "es": figures, "fr": figures,
                "it": figures, "lt": figures, "pl": figures, "pt": figures,
            },
        }))
        .unwrap();

        // Exercise
        let chosen = chosen_model("GPT-6.1 Terra", "gpt-6.1-terra", &[benchmarked_model]);

        // Verify
        assert_eq!(chosen, None);
    }

    #[test]
    fn writing_a_model_that_is_not_benchmarked_chooses_it_as_written() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let benchmarked_model: BenchmarkedModel = serde_json::from_value(json!({
            "id": "gpt-6.2-sol",
            "name": "GPT-6.2 Sol",
            "best": { "correctness": true, "time": true, "cost": true },
            "figures": {
                "de": figures, "en": figures, "es": figures, "fr": figures,
                "it": figures, "lt": figures, "pl": figures, "pt": figures,
            },
        }))
        .unwrap();

        // Exercise
        let chosen = chosen_model("gpt-6.1-terra-mini", "gpt-6.1-terra", &[benchmarked_model]);

        // Verify
        assert_eq!(chosen.as_deref(), Some("gpt-6.1-terra-mini"));
    }

    #[test]
    fn a_blank_field_chooses_the_default() {
        // Exercise
        let chosen = chosen_model("  ", "gpt-6.1-terra", &[]);

        // Verify
        assert_eq!(chosen, None);
    }
}
