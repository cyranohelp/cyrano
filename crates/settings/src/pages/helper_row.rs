use std::time::SystemTime;

use cyrano_configuration::ShownName;
use cyrano_theme::{GREEN, INK, OUTLINE, Portrait, SECONDARY_TEXT, SURFACE, Typeface, YELLOW};
use eframe::egui::epaint::TextShape;
use eframe::egui::{
    Align, Color32, CursorIcon, Id, Key, Label, Layout, Rect, Response, RichText, Sense, Stroke, Ui, Vec2, vec2,
};

use crate::Helper;
use crate::helpers::helpers_state::{Draft, RowState};
use crate::helpers::key_received_date::KeyReceivedDate;
use crate::pages::helpers_action::HelpersAction;
use crate::pages::pairing_code_field::pairing_code_field;
use crate::pages::pairing_instruction::pairing_instruction;
use crate::pages::row_expansion::RowExpansion;
use crate::pages::row_frame::{CONTENTS_GAP, ROW_PADDING, name_and_detail, row_frame, tall_row_frame};
use crate::pages::waiting_word::waiting_word;
use crate::settings_theme::{BODY_SIZE, DETAIL_SIZE, OUTLINE_WIDTH, ROW_HEIGHT};
use crate::text::{HelpersPageText, TextFieldMenuText};
use crate::widgets::{
    ButtonLook, IconButtonLook, LineIcon, StatusTone, icon_button, row_status_line, settings_button, small_field,
};

const BADGE_SIZE: f32 = 24.0;
/// A status line's height under the name: its bold text's.
const STATUS_LINE_HEIGHT: f32 = 23.0;
/// The text beside the portrait, from the row's left edge: the name, what
/// the row says under it, and the instruction under the top line.
const TEXT_LEFT: f32 = ROW_PADDING + Portrait::ROW_SIZE + CONTENTS_GAP;
/// Between the instruction and the row's bottom edge.
const INSTRUCTION_BOTTOM_MARGIN: f32 = 14.0;

/// The row of a helper, as `row_state` says, with its buttons. While the
/// pairing code shows, the row grows to show under its top line where the
/// helper types it, and shrinks back once it is gone, both in a transition.
pub(crate) fn helper_row(
    ui: &mut Ui,
    helper: &Helper,
    row_state: &RowState,
    page_text: &HelpersPageText,
) -> Option<HelpersAction> {
    let pairing_code_shown = match row_state {
        RowState::PairingCodeShown { .. } => true,
        RowState::Pending | RowState::KeyReceived | RowState::KeySince { .. } => false,
    };
    let openness = RowExpansion::openness_of(ui, Id::unique(("helper_row_expansion", helper.id)), pairing_code_shown);
    // The instruction stays while the row shrinks, whatever it shows then.
    let instruction = (openness > 0.0).then(|| {
        let wrap_width = ui.available_width() - TEXT_LEFT - ROW_PADDING;
        pairing_instruction(ui, page_text.pairing_instruction_template, helper.name.as_str(), wrap_width)
    });
    let instruction_height = instruction.as_ref().map_or(0.0, |instruction| instruction.size().y);
    let (action, row_rect) = tall_row_frame(ui, row_height(openness, instruction_height), |ui| {
        let photo = row_portrait(ui, helper.name.as_str(), helper.photo.as_deref(), Sense::hover());
        if let RowState::KeyReceived = row_state {
            photo_badge(ui, photo.rect, GREEN, LineIcon::Tick);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // In a scope of their own: egui names a widget after how many
            // came before it, and the states differ in their buttons. The
            // name, drawn after them, is then the same widget in every state.
            let action = ui.scope(|ui| row_buttons(ui, helper, row_state, page_text)).inner;
            let detail_height = match row_state {
                RowState::KeySince { .. } => ui.fonts_mut(|fonts| fonts.row_height(&Typeface::regular(DETAIL_SIZE))),
                RowState::Pending | RowState::PairingCodeShown { .. } | RowState::KeyReceived => STATUS_LINE_HEIGHT,
            };
            name_and_detail(ui, helper.name.as_str(), detail_height, |ui| row_detail(ui, row_state, page_text));
            action
        })
        .inner
    });
    if let Some(instruction) = instruction {
        // Inside the row, which is shorter than the instruction while it
        // grows and shrinks.
        let painter = ui.painter().with_clip_rect(row_rect);
        let position = row_rect.min + vec2(TEXT_LEFT, ROW_HEIGHT);
        painter.add(TextShape::new(position, instruction, SECONDARY_TEXT).with_opacity_factor(openness));
    }
    action
}

/// The height of a helper's row that is `openness` expanded, from 0 to 1,
/// with an instruction `instruction_height` tall under its top line.
fn row_height(openness: f32, instruction_height: f32) -> f32 {
    ROW_HEIGHT + openness * (instruction_height + INSTRUCTION_BOTTOM_MARGIN)
}

/// The row of `draft`: its photo, which opens the file dialog, its name's
/// field, and its buttons, "Cancel" before the main one.
pub(crate) fn draft_row(
    ui: &mut Ui,
    draft: &mut Draft,
    page_text: &HelpersPageText,
    text_field_menu_text: &TextFieldMenuText,
) -> Option<HelpersAction> {
    row_frame(ui, |ui| {
        let photo_clicked = editable_portrait(ui, &draft.name, draft.photo.as_deref(), page_text);
        let mut action = photo_clicked.then_some(HelpersAction::PickPhoto);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let named = ShownName::of_typed(&draft.name).is_some();
            let confirm_action = || match draft.id {
                None => HelpersAction::AddWithPairingCode,
                Some(_) => HelpersAction::SaveDraft,
            };
            let label = match draft.id {
                None => page_text.generate_pairing_code,
                Some(_) => page_text.save,
            };
            if settings_button(ui, label, ButtonLook::Primary, named).clicked() {
                action = Some(confirm_action());
            }
            if settings_button(ui, page_text.cancel, ButtonLook::Secondary, true).clicked() {
                action = Some(HelpersAction::CancelDraft);
            }
            let confirm = confirm_action();
            let name_field = small_name_field(ui, &mut draft.name, page_text.name_hint, text_field_menu_text);
            if draft.name_focus_requested {
                name_field.request_focus();
                name_field.scroll_to_me(None);
                draft.name_focus_requested = false;
            }
            if name_field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) && named {
                action = Some(confirm);
            }
        });
        action
    })
}

/// The S field for a name, across the row's free width, as tall as the
/// buttons beside it.
pub(crate) fn small_name_field(
    ui: &mut Ui,
    name: &mut String,
    hint: &str,
    text_field_menu_text: &TextFieldMenuText,
) -> Response {
    let free_width = ui.available_width();
    small_field(
        ui,
        name,
        |name_field| {
            name_field
                .hint_text(RichText::new(hint).font(Typeface::regular(BODY_SIZE)).color(OUTLINE))
                .char_limit(ShownName::MAXIMUM_CHARACTERS)
                .background_color(SURFACE)
                .desired_width(free_width)
        },
        text_field_menu_text,
    )
}

/// The portrait of `name`, with the camera's badge, which a click on opens
/// the file dialog, as its label under the pointer says. Returns whether it
/// was clicked.
pub(crate) fn editable_portrait(ui: &mut Ui, name: &str, photo: Option<&[u8]>, page_text: &HelpersPageText) -> bool {
    let photo_label = if photo.is_some() { page_text.change_photo } else { page_text.choose_photo };
    let portrait = row_portrait(ui, name, photo, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(photo_label);
    photo_badge(ui, portrait.rect, YELLOW, LineIcon::Camera);
    portrait.clicked()
}

/// The portrait of `name`, in a row's size, with its
/// response, with `sense`.
fn row_portrait(ui: &mut Ui, name: &str, photo: Option<&[u8]>, sense: Sense) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(Portrait::ROW_SIZE), sense);
    Portrait { name, photo, rect, initial_size: Portrait::ROW_INITIAL_SIZE }.paint(ui.painter());
    response
}

/// The round badge at the photo's bottom right corner: `icon` in ink on
/// `fill`.
fn photo_badge(ui: &Ui, photo: Rect, fill: Color32, icon: LineIcon) {
    let centre = photo.right_bottom() + Vec2::splat(5.0 - BADGE_SIZE / 2.0);
    let painter = ui.painter();
    painter.circle(centre, BADGE_SIZE / 2.0, fill, Stroke::new(OUTLINE_WIDTH, SURFACE));
    icon.paint(painter, Rect::from_center_size(centre, Vec2::splat(14.0)), INK, 2.8);
}

/// What the row says under the name: when the helper received their key,
/// or a status line while they wait for it.
fn row_detail(ui: &mut Ui, row_state: &RowState, page_text: &HelpersPageText) {
    match row_state {
        RowState::Pending => row_status_line(ui, StatusTone::Attention, page_text.no_key_yet),
        RowState::PairingCodeShown { .. } => waiting_word(ui, page_text.waiting),
        RowState::KeyReceived => row_status_line(ui, StatusTone::Success, page_text.key_received),
        RowState::KeySince { key_received_at } => {
            let key_since = key_since(*key_received_at, page_text);
            let detail = RichText::new(key_since).font(Typeface::regular(DETAIL_SIZE)).color(SECONDARY_TEXT);
            ui.add(Label::new(detail).truncate());
        }
    }
}

/// The row's buttons, from the right, as a right-to-left layout places
/// them: the main one, then the others before it.
fn row_buttons(
    ui: &mut Ui,
    helper: &Helper,
    row_state: &RowState,
    page_text: &HelpersPageText,
) -> Option<HelpersAction> {
    let with_name = |template: &str| template.replace("{name}", helper.name.as_str());
    let mut action = None;
    match row_state {
        RowState::PairingCodeShown { pairing_code } => {
            if settings_button(ui, page_text.close, ButtonLook::Secondary, true).clicked() {
                action = Some(HelpersAction::ClosePairingCode);
            }
            if let Some(pairing_code) = pairing_code {
                pairing_code_field(ui, pairing_code);
            }
        }
        RowState::Pending | RowState::KeyReceived | RowState::KeySince { .. } => {
            let helper_id = helper.id;
            if let RowState::Pending = row_state
                && settings_button(ui, page_text.generate_pairing_code, ButtonLook::Primary, true).clicked()
            {
                action = Some(HelpersAction::GeneratePairingCode { helper_id });
            }
            let remove_label = with_name(page_text.remove_template);
            if icon_button(ui, LineIcon::Bin, IconButtonLook::Danger, &remove_label).clicked() {
                action = Some(HelpersAction::Remove { helper_id });
            }
            let edit_label = with_name(page_text.edit_template);
            if icon_button(ui, LineIcon::Pencil, IconButtonLook::Neutral, &edit_label).clicked() {
                action = Some(HelpersAction::StartEditing { helper_id });
            }
        }
    }
    action
}

fn key_since(key_received_at: SystemTime, page_text: &HelpersPageText) -> String {
    let current_year = KeyReceivedDate::of(SystemTime::now()).year;
    let key_received_date = KeyReceivedDate::of(key_received_at);
    (page_text.key_since)(key_received_date, key_received_date.year != current_year)
}

#[cfg(test)]
mod tests {
    use cyrano_configuration::{HelperId, Language};
    use eframe::egui::{Context, Rangef, RawInput, UiBuilder, pos2};

    use super::*;
    use crate::pages::pinned_title_page::pinned_title_page;
    use crate::settings_style::settings_style;
    use crate::settings_theme::ROW_GAP;
    use crate::text::SettingsText;
    use crate::widgets::settings_button_with_icon;

    /// Between the rows of the helpers page's list.
    const LIST_SPACING: f32 = 10.0;

    /// Where one frame placed each row of the list, from its top to its
    /// bottom, and the top of the button under the list.
    struct ListLayout {
        row_spans: Vec<Rangef>,
        add_button_top: f32,
    }

    /// Draws the rows of `helpers` as the helpers page draws its list, inside
    /// the pinned-title page of a window as large as the settings window's,
    /// in its style, in English, followed by the button that adds a helper,
    /// on a frame for each of `frames`: its time in seconds and each row's
    /// state. Returns where each frame placed the rows and the button.
    fn list_layouts(helpers: &[Helper], frames: Vec<(f64, Vec<RowState>)>) -> Vec<ListLayout> {
        let context = Context::default();
        Typeface::install(&context);
        context.set_global_style(settings_style());
        let page_text = SettingsText::of(Language::English).helpers;
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let page_rect = Rect::from_min_max(pos2(288.0, 32.0), pos2(900.0, 616.0));
        let mut list_layouts = Vec::new();
        for (time, row_states) in frames {
            let raw_input = RawInput { screen_rect: Some(window_rect), time: Some(time), ..RawInput::default() };
            context
                .run_ui(raw_input, |ui| {
                    ui.scope_builder(UiBuilder::new().max_rect(page_rect), |ui| {
                        pinned_title_page(ui, "Remote support", |ui| {
                            ui.spacing_mut().item_spacing.y = ROW_GAP;
                            let row_spans = ui
                                .scope(|ui| {
                                    ui.spacing_mut().item_spacing.y = LIST_SPACING;
                                    let mut row_spans = Vec::new();
                                    for (helper, row_state) in helpers.iter().zip(&row_states) {
                                        let row_top = ui.cursor().top();
                                        helper_row(ui, helper, row_state, page_text);
                                        row_spans.push(Rangef::new(row_top, ui.min_rect().bottom()));
                                    }
                                    row_spans
                                })
                                .inner;
                            let add_button = settings_button_with_icon(
                                ui,
                                page_text.add_helper,
                                ButtonLook::Secondary,
                                true,
                                LineIcon::Plus,
                            );
                            list_layouts.push(ListLayout { row_spans, add_button_top: add_button.rect.top() });
                        });
                    });
                })
                .drop_without_applying_deltas();
        }
        list_layouts
    }

    /// Draws the row of `helper` alone, in a page as wide as the window's,
    /// in English, on a frame for each of `frames`: its time in seconds and
    /// the row's state. Returns the row's height on the last frame.
    fn row_height_after(helper: &Helper, frames: Vec<(f64, RowState)>) -> f32 {
        let context = Context::default();
        Typeface::install(&context);
        let page_text = SettingsText::of(Language::English).helpers;
        let page_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(592.0, 600.0));
        let mut height = 0.0;
        for (time, row_state) in frames {
            let raw_input = RawInput { screen_rect: Some(page_rect), time: Some(time), ..RawInput::default() };
            context
                .run_ui(raw_input, |ui| {
                    height = ui.scope(|ui| helper_row(ui, helper, &row_state, page_text)).response.rect.height();
                })
                .drop_without_applying_deltas();
        }
        height
    }

    #[test]
    fn a_collapsed_row_is_as_tall_as_any_row() {
        // Exercise and verify
        assert_eq!(row_height(0.0, 46.0), ROW_HEIGHT);
    }

    #[test]
    fn an_expanded_row_adds_the_instruction_and_its_margin_under_the_top_line() {
        // Exercise and verify
        assert_eq!(row_height(1.0, 46.0), ROW_HEIGHT + 46.0 + 14.0);
    }

    #[test]
    fn a_helper_s_row_keeps_its_height_on_the_frame_its_pairing_code_shows() {
        // Setup SUT
        let helper = Helper {
            id: HelperId::generate().unwrap(),
            name: ShownName::of_typed("Laura").unwrap(),
            photo: None,
            key_received_at: None,
        };

        // Exercise
        let height = row_height_after(
            &helper,
            vec![
                (0.0, RowState::Pending),
                (1.0, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
            ],
        );

        // Verify
        assert_eq!(height, ROW_HEIGHT);
    }

    #[test]
    fn a_helper_s_row_has_grown_to_show_the_instruction_a_quarter_second_after_its_pairing_code_shows() {
        // Setup SUT
        let helper = Helper {
            id: HelperId::generate().unwrap(),
            name: ShownName::of_typed("Laura").unwrap(),
            photo: None,
            key_received_at: None,
        };

        // Exercise
        let height = row_height_after(
            &helper,
            vec![
                (0.0, RowState::Pending),
                (1.0, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
                (1.25, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
            ],
        );

        // Verify: the top line, three lines of instruction, and the margin.
        assert_eq!(height, 159.0);
    }

    #[test]
    fn a_helper_s_row_is_between_its_heights_while_it_grows() {
        // Setup SUT
        let helper = Helper {
            id: HelperId::generate().unwrap(),
            name: ShownName::of_typed("Laura").unwrap(),
            photo: None,
            key_received_at: None,
        };

        // Exercise
        let height = row_height_after(
            &helper,
            vec![
                (0.0, RowState::Pending),
                (1.0, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
                (1.1, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
            ],
        );

        // Verify
        assert!(height > ROW_HEIGHT && height < 159.0, "{height}");
    }

    #[test]
    fn a_helper_s_row_shrinks_back_to_its_height_a_quarter_second_after_its_pairing_code_closes() {
        // Setup SUT
        let helper = Helper {
            id: HelperId::generate().unwrap(),
            name: ShownName::of_typed("Laura").unwrap(),
            photo: None,
            key_received_at: None,
        };

        // Exercise
        let height = row_height_after(
            &helper,
            vec![
                (0.0, RowState::Pending),
                (1.0, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
                (2.0, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
                (3.0, RowState::Pending),
                (3.25, RowState::Pending),
            ],
        );

        // Verify
        assert_eq!(height, ROW_HEIGHT);
    }

    #[test]
    fn a_helper_s_row_is_still_taller_than_its_height_just_after_its_pairing_code_closes() {
        // Setup SUT
        let helper = Helper {
            id: HelperId::generate().unwrap(),
            name: ShownName::of_typed("Laura").unwrap(),
            photo: None,
            key_received_at: None,
        };

        // Exercise
        let height = row_height_after(
            &helper,
            vec![
                (0.0, RowState::Pending),
                (1.0, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
                (2.0, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) }),
                (3.0, RowState::Pending),
                (3.1, RowState::Pending),
            ],
        );

        // Verify
        assert!(height > ROW_HEIGHT, "{height}");
    }

    #[test]
    fn the_next_helper_s_row_moves_down_as_a_row_above_it_grows_to_show_its_pairing_code() {
        // Setup SUT
        let helpers = [
            Helper {
                id: HelperId::generate().unwrap(),
                name: ShownName::of_typed("Laura").unwrap(),
                photo: None,
                key_received_at: None,
            },
            Helper {
                id: HelperId::generate().unwrap(),
                name: ShownName::of_typed("Marco").unwrap(),
                photo: None,
                key_received_at: None,
            },
        ];

        // Exercise
        let pairing_code_shown = || RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) };
        let mut frames = vec![(0.0, vec![RowState::Pending, RowState::Pending])];
        for time in [1.0, 1.05, 1.1, 1.15, 1.2, 1.25, 1.5] {
            frames.push((time, vec![pairing_code_shown(), RowState::Pending]));
        }
        let list_layouts = list_layouts(&helpers, frames);

        // Verify: the first row has grown, and on every frame the second
        // starts under it.
        assert_eq!(list_layouts.last().unwrap().row_spans[0].span(), 159.0);
        for list_layout in &list_layouts {
            let [first_row, second_row] = list_layout.row_spans[..] else { panic!("two rows") };
            assert!(second_row.min >= first_row.max + LIST_SPACING, "{first_row:?} {second_row:?}");
        }
    }

    #[test]
    fn the_next_helper_s_row_moves_back_up_as_a_row_above_it_shrinks_once_its_pairing_code_closes() {
        // Setup SUT
        let helpers = [
            Helper {
                id: HelperId::generate().unwrap(),
                name: ShownName::of_typed("Laura").unwrap(),
                photo: None,
                key_received_at: None,
            },
            Helper {
                id: HelperId::generate().unwrap(),
                name: ShownName::of_typed("Marco").unwrap(),
                photo: None,
                key_received_at: None,
            },
        ];

        // Exercise
        let pairing_code_shown = || RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) };
        let mut frames = vec![
            (0.0, vec![RowState::Pending, RowState::Pending]),
            (1.0, vec![pairing_code_shown(), RowState::Pending]),
            (2.0, vec![pairing_code_shown(), RowState::Pending]),
        ];
        for time in [3.0, 3.05, 3.1, 3.15, 3.2, 3.25, 3.5] {
            frames.push((time, vec![RowState::Pending, RowState::Pending]));
        }
        let list_layouts = list_layouts(&helpers, frames);

        // Verify: on every frame the second row starts under the first, and
        // right under it once the first is back to its height.
        for list_layout in &list_layouts {
            let [first_row, second_row] = list_layout.row_spans[..] else { panic!("two rows") };
            assert!(second_row.min >= first_row.max + LIST_SPACING, "{first_row:?} {second_row:?}");
        }
        let [first_row, second_row] = list_layouts.last().unwrap().row_spans[..] else { panic!("two rows") };
        assert_eq!(second_row.min - first_row.min, ROW_HEIGHT + LIST_SPACING);
    }

    #[test]
    fn the_add_button_moves_down_as_a_row_of_the_list_grows_to_show_its_pairing_code() {
        // Setup SUT
        let helpers = [
            Helper {
                id: HelperId::generate().unwrap(),
                name: ShownName::of_typed("Laura").unwrap(),
                photo: None,
                key_received_at: None,
            },
            Helper {
                id: HelperId::generate().unwrap(),
                name: ShownName::of_typed("Marco").unwrap(),
                photo: None,
                key_received_at: None,
            },
        ];

        // Exercise
        let pairing_code_shown = || RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) };
        let mut frames = vec![(0.0, vec![RowState::Pending, RowState::Pending])];
        for time in [1.0, 1.05, 1.1, 1.15, 1.2, 1.25, 1.5] {
            frames.push((time, vec![pairing_code_shown(), RowState::Pending]));
        }
        let list_layouts = list_layouts(&helpers, frames);

        // Verify: on every frame the button is under the first row, then
        // the second row.
        for list_layout in &list_layouts {
            let first_row = list_layout.row_spans[0];
            let add_button_top = list_layout.add_button_top;
            assert!(
                add_button_top >= first_row.max + LIST_SPACING + ROW_HEIGHT + ROW_GAP,
                "{first_row:?} {add_button_top}"
            );
        }
    }

    #[test]
    fn a_helper_s_name_stays_the_same_widget_when_its_pairing_code_shows() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        // egui's own check, off by default since egui 0.36: it outlines
        // in red a widget whose place another widget takes from one frame to
        // the next.
        context.global_style_mut(|style| style.debug.warn_if_rect_changes_id = true);
        let page_text = SettingsText::of(Language::English).helpers;
        let page_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(592.0, 600.0));
        let helper = Helper {
            id: HelperId::generate().unwrap(),
            name: ShownName::of_typed("Laura").unwrap(),
            photo: None,
            key_received_at: None,
        };
        let draw = |time: f64, row_state: RowState| {
            let raw_input = RawInput { screen_rect: Some(page_rect), time: Some(time), ..RawInput::default() };
            let mut full_output = context.run_ui(raw_input, |ui| {
                helper_row(ui, &helper, &row_state, page_text);
            });
            full_output.textures_delta.clear();
            full_output
        };
        draw(0.0, RowState::Pending);

        // Exercise
        let full_output = draw(0.1, RowState::PairingCodeShown { pairing_code: Some("609 953 243".to_string()) });

        // Verify
        let outlined_in_red = full_output.shapes.iter().any(|clipped_shape| {
            matches!(
                &clipped_shape.shape,
                eframe::egui::Shape::Rect(rect_shape) if rect_shape.stroke.color == eframe::egui::Color32::RED
            )
        });
        assert!(!outlined_in_red, "a widget of the row changed while it kept its place");
    }
}
