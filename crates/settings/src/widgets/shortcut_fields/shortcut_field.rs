use cyrano_configuration::Shortcut;
use cyrano_theme::{OUTLINE, RAISED, SURFACE, TEXT, Typeface, YELLOW};
use eframe::egui::{
    Color32, CornerRadius, CursorIcon, Event, Id, Key, Modifiers, Rect, Role, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, pos2, vec2,
};

use crate::settings_theme::{BODY_SIZE, CONTROL_HEIGHT, CONTROL_RADIUS, OUTLINE_WIDTH};
use crate::text::SpecialKeyNames;
use crate::widgets::form_look::FormLook;
use crate::widgets::shortcut_fields::code_name::code_name;
#[cfg(target_os = "linux")]
use crate::widgets::shortcut_fields::special_key_reader::SpecialKeyReader;

/// What the shortcut field says beside the key.
pub(crate) struct ShortcutFieldText<'a> {
    pub(crate) click_to_change: &'static str,
    pub(crate) press_new_key: &'static str,
    pub(crate) special_key_names: &'a SpecialKeyNames,
}

const CAP_PADDING: f32 = 10.0;

/// The shortcut as a key cap, which a click makes record the next key
/// combination pressed: modifiers held with one other key, or a function key
/// alone. Escape, or a click elsewhere, stops recording and keeps it.
/// `shortcut` holds the configuration's text, such as `Ctrl+Alt+KeyH`; blank
/// is `default_shortcut`.
pub(crate) fn shortcut_field(
    ui: &mut Ui,
    id_salt: &str,
    shortcut: &mut String,
    default_shortcut: Shortcut,
    text: &ShortcutFieldText<'_>,
    form_look: &FormLook,
) {
    let id = Id::unique(id_salt);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), CONTROL_HEIGHT), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    // Recording ends when the field loses focus, even while it is not drawn,
    // as on another page.
    let was_recording = ui.data(|data| data.get_temp::<bool>(id)).unwrap_or(false) && response.has_focus();
    let mut recording = was_recording;
    if response.clicked() && !was_recording {
        recording = true;
        response.request_focus();
    }
    // Only from the frame after the one that started recording: Space or
    // Enter, which click a focused field, would otherwise record themselves.
    if was_recording {
        let events = ui.input(|input| input.events.clone());
        for event in events {
            let Event::Key { key, physical_key, pressed: true, modifiers, .. } = event else {
                continue;
            };
            if key == Key::Escape {
                recording = false;
                break;
            }
            // The configuration names keys by where they are, as W3C codes do.
            if let Some(code_name) = code_name(physical_key.unwrap_or(key))
                && may_be_shortcut(modifiers, &code_name, text.special_key_names)
            {
                *shortcut = shortcut_text(modifiers, code_name);
                recording = false;
                break;
            }
        }
    }
    #[cfg(target_os = "linux")]
    if record_special_key(ui, id, recording, shortcut) {
        recording = false;
    }
    ui.data_mut(|data| data.insert_temp(id, recording));
    let label = shortcut_label(shortcut, default_shortcut, text.special_key_names);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    // The design system's field: the focus is its yellow border.
    let (fill, outline) = match (recording || response.has_focus(), response.hovered()) {
        (true, _) => (SURFACE, YELLOW),
        (false, true) => (RAISED, OUTLINE),
        (false, false) => (SURFACE, RAISED),
    };
    let hint = if recording { (text.press_new_key, YELLOW) } else { (text.click_to_change, OUTLINE) };
    paint_key_field(ui, rect, (fill, outline), &label, Some(hint), form_look);
}

/// While the field of `id` is `recording`, on X11, writes to `shortcut` the
/// special key pressed, which egui does not report, if any, with the
/// modifiers held, and says whether it did. The reader of the special keys
/// lives as long as the recording.
#[cfg(target_os = "linux")]
fn record_special_key(ui: &Ui, id: Id, recording: bool, shortcut: &mut String) -> bool {
    use std::sync::Arc;

    let reader_id = id.with("special_key_reader");
    if !recording {
        ui.data_mut(|data| data.remove::<Option<Arc<SpecialKeyReader>>>(reader_id));
        return false;
    }
    let special_key_reader = ui.data_mut(|data| {
        data.get_temp_mut_or_insert_with(reader_id, || {
            // Without XInput 2, as under Wayland's XWayland for a window of
            // Wayland, only egui's keys are recorded.
            SpecialKeyReader::open().ok().map(Arc::new)
        })
        .clone()
    });
    let Some(special_key_reader) = special_key_reader else {
        return false;
    };
    // egui wakes for no key that it does not know.
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    let Some(code_name) = special_key_reader.pressed_code_name() else {
        return false;
    };
    *shortcut = shortcut_text(ui.input(|input| input.modifiers), code_name.to_string());
    true
}

/// The field at `rect`, filled and outlined with `colours`, with a key cap
/// that shows `label`, and `hint`, in its colour, beside it.
pub(crate) fn paint_key_field(
    ui: &Ui,
    rect: Rect,
    (fill, outline): (Color32, Color32),
    label: &str,
    hint: Option<(&str, Color32)>,
    form_look: &FormLook,
) {
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(CONTROL_RADIUS),
        fill,
        Stroke::new(OUTLINE_WIDTH, outline),
        StrokeKind::Inside,
    );
    let cap_galley = painter.layout_no_wrap(label.to_string(), Typeface::bold(BODY_SIZE), TEXT);
    let cap_width = (cap_galley.size().x + 2.0 * CAP_PADDING).max(form_look.key_cap_min_width);
    let cap_height = form_look.key_cap_height;
    let cap =
        Rect::from_min_size(pos2(rect.left() + 8.0, rect.center().y - cap_height / 2.0), vec2(cap_width, cap_height));
    // The outline, thicker at the bottom, shows around the raised face.
    painter.rect_filled(cap, CornerRadius::same(8), OUTLINE);
    let face = Rect::from_min_max(cap.min + vec2(1.0, 1.0), cap.max - vec2(1.0, 3.0));
    painter.rect_filled(face, CornerRadius::same(7), RAISED);
    painter.galley(cap.center() - cap_galley.size() / 2.0 - vec2(0.0, 1.0), cap_galley, TEXT);
    if let Some((hint, hint_colour)) = hint {
        let hint_galley = painter.layout_no_wrap(hint.to_string(), Typeface::regular(BODY_SIZE), hint_colour);
        painter.galley(
            pos2(cap.right() + 12.0, rect.center().y - hint_galley.size().y / 2.0),
            hint_galley,
            hint_colour,
        );
    }
}

/// Whether the key of `code_name`, with `modifiers`, may become the
/// shortcut: a function key or a special key, which `special_key_names`
/// name, or a key with Ctrl, Alt or Cmd. The shortcut takes its key from
/// every application, so Enter or Tab, pressed to move on, or a letter,
/// would stop working everywhere. On Linux egui reports no Super, which
/// cannot be recorded there.
fn may_be_shortcut(modifiers: Modifiers, code_name: &str, special_key_names: &SpecialKeyNames) -> bool {
    is_function_key(code_name)
        || special_key_names.name(code_name).is_some()
        || modifiers.ctrl
        || modifiers.alt
        || modifiers.mac_cmd
        || modifiers.command
}

fn is_function_key(code_name: &str) -> bool {
    code_name.strip_prefix('F').is_some_and(|number| number.parse::<u8>().is_ok())
}

/// Whether `shortcut`, or `default_shortcut` if it is blank, may need Fn
/// held on a laptop's keyboard: a function key, on macOS, whose MacBooks
/// give one only while fn is held, and on Windows, whose laptops often do
/// the same.
pub(crate) fn needs_fn_on_a_laptop(shortcut: &str, default_shortcut: Shortcut) -> bool {
    cfg!(any(target_os = "macos", target_os = "windows")) && has_function_key(shortcut, default_shortcut)
}

/// Whether the key of `shortcut` is a function key, which a MacBook's
/// keyboard gives only while fn is held. Blank is `default_shortcut`.
fn has_function_key(shortcut: &str, default_shortcut: Shortcut) -> bool {
    let shortcut = if shortcut.trim().is_empty() { default_shortcut.to_string() } else { shortcut.to_string() };
    shortcut.rsplit('+').next().is_some_and(|key| is_function_key(key.trim()))
}

/// The configuration's text of `modifiers` with the key of `code_name`.
fn shortcut_text(modifiers: Modifiers, code_name: String) -> String {
    let modifier_names =
        [(modifiers.ctrl, "Ctrl"), (modifiers.alt, "Alt"), (modifiers.shift, "Shift"), (modifiers.mac_cmd, "Super")];
    modifier_names
        .into_iter()
        .filter_map(|(held, name)| held.then_some(name))
        .chain(std::iter::once(code_name.as_str()))
        .collect::<Vec<_>>()
        .join("+")
}

/// The shortcut as the key cap shows it: `KeyH` as `H`, `Digit1` as `1`,
/// a special key by its name in `special_key_names`, and Super as macOS's
/// Cmd. Blank is `default_shortcut`.
pub(crate) fn shortcut_label(
    shortcut: &str,
    default_shortcut: Shortcut,
    special_key_names: &SpecialKeyNames,
) -> String {
    let shortcut = if shortcut.trim().is_empty() { default_shortcut.to_string() } else { shortcut.to_string() };
    shortcut
        .split('+')
        .map(|part| {
            let part = part.trim();
            if let Some(letter) = part.strip_prefix("Key") {
                letter.to_string()
            } else if let Some(digit) = part.strip_prefix("Digit") {
                digit.to_string()
            } else if let Some(special_key_name) = special_key_names.name(part) {
                special_key_name.to_string()
            } else if part.eq_ignore_ascii_case("super") && cfg!(target_os = "macos") {
                "Cmd".to_string()
            } else {
                part.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
mod tests {
    use cyrano_configuration::Language;

    use super::*;
    use crate::text::SettingsText;

    #[test]
    fn a_letter_with_modifiers_is_written_as_the_configuration_writes_it() {
        // Exercise
        let text = shortcut_text(Modifiers { ctrl: true, alt: true, ..Modifiers::NONE }, code_name(Key::H).unwrap());

        // Verify
        assert_eq!(text, "Ctrl+Alt+KeyH");
    }

    #[test]
    fn a_recorded_digit_parses_as_a_shortcut() {
        // Exercise
        let shortcut =
            shortcut_text(Modifiers::NONE, code_name(Key::Num7).unwrap()).parse::<cyrano_configuration::Shortcut>();

        // Verify
        assert!(shortcut.is_ok());
    }

    #[test]
    fn the_label_shows_letters_without_their_prefix() {
        // Exercise
        let label = shortcut_label(
            "Ctrl+Shift+KeyH",
            Shortcut::DEFAULT,
            &SettingsText::of(Language::English).preferences.special_key_names,
        );

        // Verify
        assert_eq!(label, "Ctrl+Shift+H");
    }

    #[test]
    fn a_blank_shortcut_shows_its_default_key() {
        // Exercise
        let label = shortcut_label(
            "  ",
            "F12".parse().unwrap(),
            &SettingsText::of(Language::English).preferences.special_key_names,
        );

        // Verify
        assert_eq!(label, "F12");
    }

    #[test]
    fn a_letter_without_ctrl_alt_or_cmd_cannot_become_the_shortcut() {
        // Exercise
        let may_be = may_be_shortcut(
            Modifiers::SHIFT,
            "KeyH",
            &SettingsText::of(Language::English).preferences.special_key_names,
        );

        // Verify
        assert!(!may_be);
    }

    #[test]
    fn enter_alone_cannot_become_the_shortcut() {
        // Exercise
        let may_be = may_be_shortcut(
            Modifiers::NONE,
            "Enter",
            &SettingsText::of(Language::English).preferences.special_key_names,
        );

        // Verify
        assert!(!may_be);
    }

    #[test]
    fn a_function_key_alone_can_become_the_shortcut() {
        // Exercise
        let may_be =
            may_be_shortcut(Modifiers::NONE, "F9", &SettingsText::of(Language::English).preferences.special_key_names);

        // Verify
        assert!(may_be);
    }

    #[test]
    fn a_letter_with_ctrl_can_become_the_shortcut() {
        // Exercise
        let may_be = may_be_shortcut(
            Modifiers::CTRL,
            "KeyH",
            &SettingsText::of(Language::English).preferences.special_key_names,
        );

        // Verify
        assert!(may_be);
    }

    #[test]
    fn the_default_shortcut_has_a_function_key() {
        // Exercise
        let function_key = has_function_key("", Shortcut::DEFAULT);

        // Verify
        assert!(function_key);
    }

    #[test]
    fn a_function_key_with_modifiers_has_a_function_key() {
        // Exercise
        let function_key = has_function_key("Ctrl+F9", Shortcut::DEFAULT);

        // Verify
        assert!(function_key);
    }

    #[test]
    fn a_letter_with_modifiers_has_no_function_key() {
        // Exercise
        let function_key = has_function_key("Ctrl+Alt+KeyF", Shortcut::DEFAULT);

        // Verify
        assert!(!function_key);
    }

    #[test]
    fn the_label_shows_a_special_key_by_its_name() {
        // Exercise
        let label = shortcut_label(
            "LaunchApp2",
            Shortcut::DEFAULT,
            &SettingsText::of(Language::Italian).preferences.special_key_names,
        );

        // Verify
        assert_eq!(label, "Calcolatrice");
    }

    #[test]
    fn a_special_key_alone_may_be_the_shortcut() {
        // Exercise
        let may_be = may_be_shortcut(
            Modifiers::NONE,
            "LaunchApp2",
            &SettingsText::of(Language::English).preferences.special_key_names,
        );

        // Verify
        assert!(may_be);
    }
}
