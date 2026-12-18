use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{Button, PointerButton, Response, TextEdit, Ui, ViewportCommand};

use crate::text::TextFieldMenuText;
use crate::widgets::menu_style::menu_style;

/// Shows `text_edit` with the menu that a secondary click on it opens, as on
/// the system's own text fields: cut, copy, paste and select all, for a user
/// who pastes with the mouse. egui's text fields have only the keyboard's
/// shortcuts. Cut, copy and paste ask the window for what the shortcuts do,
/// through the system's clipboard, and give the field back its focus, which
/// the press on the menu took, so that the field takes what the window sends
/// at the next frame. A field of a `password` hides its text, which can then
/// be neither cut nor copied: egui's own cut, in a password, would remove the
/// selection without copying it.
pub(crate) fn text_field_with_menu(
    ui: &mut Ui,
    text_edit: TextEdit<'_>,
    password: bool,
    text_field_menu_text: &TextFieldMenuText,
) -> Response {
    let text_edit_output = text_edit.password(password).show(ui);
    let text_field = text_edit_output.response.response;
    let mut text_edit_state = text_edit_output.state;
    // egui's field moves its cursor where any button presses, the secondary
    // one too, and drops its selection when it loses the focus, as to a press
    // on the menu. As on the system's fields, a secondary press on the
    // selection keeps it, and one elsewhere moves the cursor there; the menu
    // then acts on what that press left, kept for as long as it is open.
    let menu_selection_id = text_field.id.with("menu_selection");
    let secondary_press =
        text_field.hovered() && ui.input(|input| input.pointer.button_pressed(PointerButton::Secondary));
    let remembered_selection = ui.data(|data| data.get_temp::<Option<CCursorRange>>(menu_selection_id)).flatten();
    let field_cursor = text_edit_state.cursor.char_range();
    let menu_selection = match (secondary_press, remembered_selection, field_cursor) {
        (true, Some(selection), Some(field_cursor)) if !selection.is_empty() && selection.contains(field_cursor) => {
            text_edit_state.cursor.set_char_range(Some(selection));
            text_edit_state.clone().store(ui.ctx(), text_field.id);
            Some(selection)
        }
        (true, _, _) => field_cursor,
        (false, _, _) if text_field.context_menu_opened() => remembered_selection,
        (false, _, _) => field_cursor,
    };
    ui.data_mut(|data| data.insert_temp(menu_selection_id, menu_selection));
    // The galley of a password is masked, one character for each of the
    // text's.
    let character_count = text_edit_output.galley.text().chars().count();
    let can_cut_or_copy = !password && menu_selection.is_some_and(|selection| !selection.is_empty());
    text_field.context_menu(|ui| {
        menu_style(ui);
        let cut = ui.add_enabled(can_cut_or_copy, Button::new(text_field_menu_text.cut)).clicked();
        let copy = ui.add_enabled(can_cut_or_copy, Button::new(text_field_menu_text.copy)).clicked();
        let paste = ui.button(text_field_menu_text.paste).clicked();
        let select_all = ui.add_enabled(character_count > 0, Button::new(text_field_menu_text.select_all)).clicked();
        let whole_text = CCursorRange::two(CCursor::new(0), CCursor::new(character_count));
        let (selection, window_command) = match (cut, copy, paste, select_all) {
            (true, _, _, _) => (menu_selection, Some(ViewportCommand::RequestCut)),
            (_, true, _, _) => (menu_selection, Some(ViewportCommand::RequestCopy)),
            (_, _, true, _) => (menu_selection, Some(ViewportCommand::RequestPaste)),
            (_, _, _, true) => (Some(whole_text), None),
            (false, false, false, false) => return,
        };
        text_edit_state.cursor.set_char_range(selection);
        text_edit_state.store(ui.ctx(), text_field.id);
        text_field.request_focus();
        if let Some(window_command) = window_command {
            ui.ctx().send_viewport_cmd(window_command);
        }
    });
    text_field
}

#[cfg(test)]
mod tests {
    use eframe::egui::accesskit::TreeUpdate;
    use eframe::egui::text::{CCursor, CCursorRange};
    use eframe::egui::text_edit::TextEditState;
    use eframe::egui::{
        Context, Event, Id, Modifiers, OutputCommand, PointerButton, Pos2, RawInput, Rect, TextEdit, ViewportCommand,
        ViewportId, pos2, vec2,
    };

    use super::text_field_with_menu;
    use cyrano_configuration::Language;

    use crate::text::{SettingsText, TextFieldMenuText};

    const TEXT_FIELD_ID: &str = "text_field";

    /// A window that holds one text field, with its menu in
    /// `text_field_menu_text`, and
    /// answers the requests to cut, copy and paste as eframe does: with the
    /// event of the same name at the next frame, a paste with what
    /// `clipboard` holds. It keeps what the field copied.
    struct TextFieldWindow {
        context: Context,
        text: String,
        password: bool,
        text_field_menu_text: &'static TextFieldMenuText,
        clipboard: String,
        events_of_next_frame: Vec<Event>,
        copied_text: Option<String>,
        text_field_rect: Rect,
        menu_tree: Option<TreeUpdate>,
        time: f64,
    }

    impl TextFieldWindow {
        fn new(
            text: &str,
            password: bool,
            text_field_menu_text: &'static TextFieldMenuText,
            clipboard: &str,
        ) -> TextFieldWindow {
            let context = Context::default();
            context.enable_accesskit();
            let mut text_field_window = TextFieldWindow {
                context,
                text: text.to_string(),
                password,
                text_field_menu_text,
                clipboard: clipboard.to_string(),
                events_of_next_frame: Vec::new(),
                copied_text: None,
                text_field_rect: Rect::NOTHING,
                menu_tree: None,
                time: 0.0,
            };
            text_field_window.run_frame(Vec::new());
            text_field_window
        }

        fn run_frame(&mut self, mut events: Vec<Event>) {
            self.time += 0.1;
            events.append(&mut self.events_of_next_frame);
            let raw_input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0))),
                time: Some(self.time),
                events,
                ..RawInput::default()
            };
            let mut text_field_rect = Rect::NOTHING;
            let mut full_output = self.context.run_ui(raw_input, |ui| {
                let text_edit = TextEdit::singleline(&mut self.text).id(Id::unique(TEXT_FIELD_ID));
                let text_field = text_field_with_menu(ui, text_edit, self.password, self.text_field_menu_text);
                text_field_rect = text_field.rect;
            });
            full_output.textures_delta.clear();
            self.text_field_rect = text_field_rect;
            for output_command in &full_output.platform_output.commands {
                if let OutputCommand::CopyText(copied_text) = output_command {
                    self.copied_text = Some(copied_text.clone());
                }
            }
            if let Some(viewport_output) = full_output.viewport_output.get(&ViewportId::ROOT) {
                for viewport_command in &viewport_output.commands {
                    #[expect(clippy::wildcard_enum_match_arm, reason = "egui's commands; the window answers three")]
                    match viewport_command {
                        ViewportCommand::RequestCut => self.events_of_next_frame.push(Event::Cut),
                        ViewportCommand::RequestCopy => self.events_of_next_frame.push(Event::Copy),
                        ViewportCommand::RequestPaste => {
                            self.events_of_next_frame.push(Event::Paste(self.clipboard.clone()));
                        }
                        _ => {}
                    }
                }
            }
            self.menu_tree = full_output.platform_output.accesskit_update;
        }

        fn click(&mut self, position: Pos2, button: PointerButton) {
            self.run_frame(vec![Event::PointerMoved(position)]);
            let press = Event::PointerButton { pos: position, button, pressed: true, modifiers: Modifiers::NONE };
            self.run_frame(vec![press]);
            let release = Event::PointerButton { pos: position, button, pressed: false, modifiers: Modifiers::NONE };
            self.run_frame(vec![release]);
            self.run_frame(Vec::new());
        }

        /// Opens the menu with a secondary click on the text's first
        /// character.
        fn open_menu(&mut self) {
            self.click(self.text_field_rect.left_center() + vec2(6.0, 0.0), PointerButton::Secondary);
        }

        /// Clicks the item of the open menu that `label` names, and runs
        /// the frame that takes what the window answers.
        fn choose(&mut self, label: &str) {
            let menu_tree = self.menu_tree.as_ref().expect("the window describes its widgets");
            let item_bounds = menu_tree
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some(label))
                .and_then(|(_, node)| node.bounds())
                .expect("the menu has the item");
            self.click(pos2(item_bounds.x0 as f32 + 4.0, item_bounds.y0 as f32 + 4.0), PointerButton::Primary);
            self.run_frame(Vec::new());
        }

        /// Selects `selection` in the focused field, as a drag across it
        /// does.
        fn select(&mut self, selection: CCursorRange) {
            let text_field_id = Id::unique(TEXT_FIELD_ID);
            self.context.memory_mut(|memory| memory.request_focus(text_field_id));
            self.run_frame(Vec::new());
            let mut text_edit_state = TextEditState::load(&self.context, text_field_id).expect("the field is shown");
            text_edit_state.cursor.set_char_range(Some(selection));
            text_edit_state.store(&self.context, text_field_id);
            self.run_frame(Vec::new());
        }

        fn selection(&self) -> Option<CCursorRange> {
            TextEditState::load(&self.context, Id::unique(TEXT_FIELD_ID)).and_then(|state| state.cursor.char_range())
        }
    }

    #[test]
    fn paste_in_the_menu_of_a_password_field_inserts_the_clipboards_text() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("", true, text_field_menu_text, "sk-pasted");

        // Exercise
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.paste);

        // Verify
        assert_eq!(text_field_window.text, "sk-pasted");
    }

    #[test]
    fn paste_in_the_menu_replaces_the_selected_text() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("gpt-model", false, text_field_menu_text, "gemini");

        // Exercise
        text_field_window.select(CCursorRange::two(CCursor::new(0), CCursor::new(3)));
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.paste);

        // Verify
        assert_eq!(text_field_window.text, "gemini-model");
    }

    #[test]
    fn select_all_in_the_menu_selects_the_whole_text() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("gpt-model", false, text_field_menu_text, "");

        // Exercise
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.select_all);

        // Verify
        let whole_text = CCursorRange::two(CCursor::new(0), CCursor::new(9));
        assert_eq!(text_field_window.selection(), Some(whole_text));
    }

    #[test]
    fn copy_in_the_menu_copies_the_selected_text() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("gpt-model", false, text_field_menu_text, "");

        // Exercise
        text_field_window.select(CCursorRange::two(CCursor::new(0), CCursor::new(3)));
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.copy);

        // Verify
        assert_eq!(text_field_window.copied_text.as_deref(), Some("gpt"));
    }

    #[test]
    fn cut_in_the_menu_removes_the_selected_text() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("gpt-model", false, text_field_menu_text, "");

        // Exercise
        text_field_window.select(CCursorRange::two(CCursor::new(0), CCursor::new(4)));
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.cut);

        // Verify
        assert_eq!(text_field_window.text, "model");
    }

    #[test]
    fn copy_in_the_menu_of_a_password_field_copies_nothing() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("sk-secret", true, text_field_menu_text, "");

        // Exercise
        text_field_window.select(CCursorRange::two(CCursor::new(0), CCursor::new(9)));
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.copy);

        // Verify
        assert_eq!(text_field_window.copied_text, None);
    }

    #[test]
    fn cut_in_the_menu_of_a_password_field_leaves_the_text() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("sk-secret", true, text_field_menu_text, "");

        // Exercise
        text_field_window.select(CCursorRange::two(CCursor::new(0), CCursor::new(9)));
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.cut);

        // Verify
        assert_eq!(text_field_window.text, "sk-secret");
    }

    #[test]
    fn paste_in_the_menu_after_a_secondary_click_off_the_selection_inserts_where_the_click_was() {
        // Setup SUT
        let text_field_menu_text = SettingsText::of(Language::English).text_field_menu;
        let mut text_field_window = TextFieldWindow::new("gpt-model", false, text_field_menu_text, "new-");

        // Exercise
        text_field_window.select(CCursorRange::two(CCursor::new(4), CCursor::new(9)));
        text_field_window.open_menu();
        text_field_window.choose(text_field_menu_text.paste);

        // Verify
        assert_eq!(text_field_window.text, "new-gpt-model");
    }
}
