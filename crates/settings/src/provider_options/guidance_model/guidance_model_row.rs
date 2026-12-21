use cyrano_configuration::{KeyedAiProvider, Language};
use cyrano_theme::YELLOW;
use eframe::egui::{Align, Hyperlink, Layout, Popup, Rect, RichText, SetOpenCommand, Ui, pos2};

use crate::provider_options::guidance_model::model_field::model_field;
use crate::provider_options::guidance_model::model_menu::model_menu;
use crate::provider_options::guidance_model::model_menu_benchmark::ModelMenuBenchmark;
use crate::settings_theme::{BODY_SIZE, SETTINGS_FORM_LOOK};
use crate::text::SettingsText;
use crate::widgets::{form_row, note};

/// The line under the field, of its note and the link: as tall as their
/// text, not as a control.
const NOTE_LINE_HEIGHT: f32 = 22.0;

/// The row of the guidance model of `keyed_ai_provider`: its field, blank
/// for `default_model`, with the menu of the models that
/// `model_menu_benchmark` lists, as wide as the form; and under it, a note
/// when the benchmark does not list the model, beside the link to the
/// benchmarks page in `language`. The menu opens when the field gets the
/// focus, and its button opens and closes it. A menu that the keyboard
/// closed gives the focus back to its button, so that the next Tab goes on
/// from there, unless the field has the focus, where the user goes on
/// writing.
pub(crate) fn guidance_model_row(
    ui: &mut Ui,
    model: &mut Option<String>,
    default_model: &str,
    keyed_ai_provider: KeyedAiProvider,
    model_menu_benchmark: &ModelMenuBenchmark,
    text: &SettingsText,
    language: Language,
) {
    let benchmarked_models = model_menu_benchmark.models(keyed_ai_provider);
    let provider_options_text = text.provider_options;
    let menu_id = ui.make_persistent_id("guidance_model_menu");
    let menu_was_open = Popup::is_id_open(ui.ctx(), menu_id);
    let form_left = ui.cursor().left();
    form_row(ui, &SETTINGS_FORM_LOOK, provider_options_text.guidance_model_label, |ui| {
        let (field, menu_button) = model_field(
            ui,
            model,
            default_model,
            benchmarked_models,
            menu_was_open,
            provider_options_text.model_menu_button,
            text.text_field_menu,
        );
        // The model that guides: blank is the default.
        let effective_model =
            model.as_deref().map(str::trim).filter(|model| !model.is_empty()).unwrap_or(default_model).to_string();
        // A press on the button gives the field the focus too: the button's
        // click then decides alone, or it would close what the press opened.
        let menu_open_command = if menu_button.clicked() {
            Some(SetOpenCommand::Toggle)
        } else if field.gained_focus() && !menu_button.is_pointer_button_down_on() {
            Some(SetOpenCommand::Bool(true))
        } else {
            None
        };
        // Shown right after its button, so that Tab goes from the button to
        // the menu's models before the link, which the menu may cover. The
        // menu is an area of its own, and takes no room in the row.
        model_menu(
            ui,
            menu_id,
            Rect::from_min_max(pos2(form_left, field.rect.top()), field.rect.max),
            menu_open_command,
            model,
            default_model,
            &effective_model,
            benchmarked_models,
            provider_options_text,
            language,
        );
        let menu_closed = menu_was_open && !Popup::is_id_open(ui.ctx(), menu_id);
        if menu_closed && !field.has_focus() && !ui.input(|input| input.pointer.any_click()) {
            menu_button.request_focus();
        }
        let model_is_benchmarked =
            benchmarked_models.iter().any(|benchmarked_model| benchmarked_model.id == effective_model);
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = NOTE_LINE_HEIGHT;
            ui.horizontal(|ui| {
                if !model_is_benchmarked {
                    note(ui, provider_options_text.not_benchmarked_note);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(Hyperlink::from_label_and_url(
                        RichText::new(provider_options_text.best_model_link).size(BODY_SIZE).color(YELLOW).underline(),
                        model_menu_benchmark.benchmarks_page_url(language),
                    ));
                });
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use cyrano_theme::Typeface;
    use eframe::egui::accesskit::{Role, TreeUpdate};
    use eframe::egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Theme, UiBuilder, vec2};
    use serde_json::json;

    use super::*;
    use crate::settings_style::settings_style;

    /// A window of the settings window's size that shows only the guidance
    /// model's row of OpenAI, in English, for `model`, whose default is
    /// `default_model`, with the menu of `model_menu_benchmark`. It reads
    /// what it shows from egui's accessibility tree, as a screen reader
    /// would.
    struct RowWindow {
        context: Context,
        model: Option<String>,
        default_model: &'static str,
        model_menu_benchmark: ModelMenuBenchmark,
        tree: Option<TreeUpdate>,
        time: f64,
    }

    impl RowWindow {
        fn new(
            model: Option<&str>,
            default_model: &'static str,
            model_menu_benchmark: ModelMenuBenchmark,
        ) -> RowWindow {
            let context = Context::default();
            context.set_theme(Theme::Dark);
            Typeface::install(&context);
            context.set_style_of(Theme::Dark, settings_style());
            context.enable_accesskit();
            let mut row_window = RowWindow {
                context,
                model: model.map(str::to_string),
                default_model,
                model_menu_benchmark,
                tree: None,
                time: 0.0,
            };
            // The first frame installs the fonts.
            row_window.run_frame(Vec::new());
            row_window.run_frame(Vec::new());
            row_window
        }

        fn run_frame(&mut self, events: Vec<Event>) {
            self.time += 0.1;
            let raw_input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(920.0, 700.0))),
                time: Some(self.time),
                events,
                ..RawInput::default()
            };
            let text = SettingsText::of(Language::English);
            let mut full_output = self.context.run_ui(raw_input, |ui| {
                let page_rect = Rect::from_min_max(pos2(288.0, 32.0), pos2(880.0, 700.0));
                ui.scope_builder(UiBuilder::new().max_rect(page_rect), |ui| {
                    guidance_model_row(
                        ui,
                        &mut self.model,
                        self.default_model,
                        KeyedAiProvider::OpenAi,
                        &self.model_menu_benchmark,
                        text,
                        Language::English,
                    );
                });
            });
            full_output.textures_delta.clear();
            self.tree = full_output.platform_output.accesskit_update;
        }

        fn tree(&self) -> &TreeUpdate {
            self.tree.as_ref().expect("the window describes its widgets")
        }

        /// Clicks the centre of the widget that `label` names.
        fn click(&mut self, label: &str) {
            let bounds = self
                .tree()
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some(label))
                .and_then(|(_, node)| node.bounds())
                .unwrap_or_else(|| panic!("the window shows {label}"));
            let position = pos2(((bounds.x0 + bounds.x1) / 2.0) as f32, ((bounds.y0 + bounds.y1) / 2.0) as f32);
            self.run_frame(vec![Event::PointerMoved(position)]);
            for pressed in [true, false] {
                let button_event = Event::PointerButton {
                    pos: position,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                self.run_frame(vec![button_event]);
            }
            self.run_frame(Vec::new());
        }

        fn press(&mut self, key: Key) {
            for pressed in [true, false] {
                let key_event =
                    Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
                self.run_frame(vec![key_event]);
            }
            self.run_frame(Vec::new());
        }

        /// The label of the widget that has the keyboard's focus.
        fn focused_label(&self) -> Option<String> {
            let tree = self.tree();
            tree.nodes.iter().find(|(id, _)| *id == tree.focus).and_then(|(_, node)| node.label().map(str::to_string))
        }

        /// Presses Tab until the widget that `label` names has the focus.
        fn tab_to(&mut self, label: &str) {
            for _ in 0..10 {
                if self.focused_label().as_deref() == Some(label) {
                    return;
                }
                self.press(Key::Tab);
            }
            panic!("Tab never reaches {label}");
        }

        fn menu_is_open(&self) -> bool {
            self.tree().nodes.iter().any(|(_, node)| node.role() == Role::ListBoxOption)
        }
    }

    #[test]
    fn clicking_the_arrow_button_opens_the_menu() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.click("Choose a model");

        // Verify
        assert!(row_window.menu_is_open());
    }

    #[test]
    fn giving_the_field_the_focus_opens_the_menu() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.press(Key::Tab);

        // Verify
        assert!(row_window.menu_is_open());
    }

    #[test]
    fn picking_a_model_from_the_menu_chooses_its_id() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.click("Choose a model");
        row_window.click("GPT-6.2 Sol");

        // Verify
        assert_eq!(row_window.model.as_deref(), Some("gpt-6.2-sol"));
    }

    #[test]
    fn picking_a_model_from_the_menu_closes_it() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.click("Choose a model");
        row_window.click("GPT-6.2 Sol");

        // Verify
        assert!(!row_window.menu_is_open());
    }

    #[test]
    fn picking_the_default_model_from_the_menu_empties_the_field() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(Some("gpt-6.2-sol"), "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.click("Choose a model");
        row_window.click("GPT-6.1 Terra");

        // Verify
        assert_eq!(row_window.model, None);
    }

    #[test]
    fn picking_a_model_with_the_keyboard_closes_the_menu() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.tab_to("GPT-6.2 Sol");
        row_window.press(Key::Enter);

        // Verify
        assert!(!row_window.menu_is_open());
    }

    #[test]
    fn picking_a_model_with_the_keyboard_gives_the_focus_back_to_the_arrow_button() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.tab_to("GPT-6.2 Sol");
        row_window.press(Key::Enter);

        // Verify
        assert_eq!(row_window.focused_label().as_deref(), Some("Choose a model"));
    }

    #[test]
    fn closing_the_menu_with_escape_gives_the_focus_back_to_the_arrow_button() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.tab_to("GPT-6.2 Sol");
        row_window.press(Key::Escape);

        // Verify
        assert_eq!(row_window.focused_label().as_deref(), Some("Choose a model"));
    }

    #[test]
    fn one_tab_after_the_arrow_button_of_an_open_menu_focuses_the_first_model() {
        // Setup SUT
        let figures = json!({ "correctness": "97%", "time": "5.1 s", "cost": "3.60 $" });
        let model_menu_benchmark: ModelMenuBenchmark = serde_json::from_value(json!({
            "benchmarks_page_paths": {
                "de": "/de/benchmarks/", "en": "/benchmarks/", "es": "/es/benchmarks/", "fr": "/fr/benchmarks/",
                "it": "/it/benchmarks/", "lt": "/lt/benchmarks/", "pl": "/pl/benchmarks/", "pt": "/pt/benchmarks/",
            },
            "models": {
                "openai": [
                    {
                        "id": "gpt-6.1-terra",
                        "name": "GPT-6.1 Terra",
                        "best": { "correctness": true, "time": true, "cost": true },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                    {
                        "id": "gpt-6.2-sol",
                        "name": "GPT-6.2 Sol",
                        "best": { "correctness": false, "time": false, "cost": false },
                        "figures": {
                            "de": figures, "en": figures, "es": figures, "fr": figures,
                            "it": figures, "lt": figures, "pl": figures, "pt": figures,
                        },
                    },
                ],
                "gemini": [],
            },
        }))
        .unwrap();
        let mut row_window = RowWindow::new(None, "gpt-6.1-terra", model_menu_benchmark);

        // Exercise
        row_window.tab_to("Choose a model");
        row_window.press(Key::Tab);

        // Verify
        assert_eq!(row_window.focused_label().as_deref(), Some("GPT-6.1 Terra"));
    }
}
