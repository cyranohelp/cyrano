use global_hotkey::hotkey::Code;

/// The keys that X names by their keysym, as xkbcommon and GTK do, with the
/// code by which the desktop app names each. The letters and the digits are
/// added apart. A shortcut on a key that is not here has no name.
const KEYSYM_CODES: [(&str, Code); 66] = [
    ("F1", Code::F1),
    ("F2", Code::F2),
    ("F3", Code::F3),
    ("F4", Code::F4),
    ("F5", Code::F5),
    ("F6", Code::F6),
    ("F7", Code::F7),
    ("F8", Code::F8),
    ("F9", Code::F9),
    ("F10", Code::F10),
    ("F11", Code::F11),
    ("F12", Code::F12),
    ("F13", Code::F13),
    ("F14", Code::F14),
    ("F15", Code::F15),
    ("F16", Code::F16),
    ("F17", Code::F17),
    ("F18", Code::F18),
    ("F19", Code::F19),
    ("F20", Code::F20),
    ("F21", Code::F21),
    ("F22", Code::F22),
    ("F23", Code::F23),
    ("F24", Code::F24),
    ("space", Code::Space),
    ("Return", Code::Enter),
    ("Tab", Code::Tab),
    ("BackSpace", Code::Backspace),
    ("Delete", Code::Delete),
    ("Insert", Code::Insert),
    ("Home", Code::Home),
    ("End", Code::End),
    ("Page_Up", Code::PageUp),
    ("Page_Down", Code::PageDown),
    ("Left", Code::ArrowLeft),
    ("Right", Code::ArrowRight),
    ("Up", Code::ArrowUp),
    ("Down", Code::ArrowDown),
    ("Escape", Code::Escape),
    ("Print", Code::PrintScreen),
    ("Pause", Code::Pause),
    ("Scroll_Lock", Code::ScrollLock),
    ("Menu", Code::ContextMenu),
    ("minus", Code::Minus),
    ("equal", Code::Equal),
    ("comma", Code::Comma),
    ("period", Code::Period),
    ("slash", Code::Slash),
    ("backslash", Code::Backslash),
    ("semicolon", Code::Semicolon),
    ("apostrophe", Code::Quote),
    ("grave", Code::Backquote),
    ("bracketleft", Code::BracketLeft),
    ("bracketright", Code::BracketRight),
    ("KP_0", Code::Numpad0),
    ("KP_1", Code::Numpad1),
    ("KP_2", Code::Numpad2),
    ("KP_3", Code::Numpad3),
    ("KP_4", Code::Numpad4),
    ("KP_5", Code::Numpad5),
    ("KP_6", Code::Numpad6),
    ("KP_7", Code::Numpad7),
    ("KP_8", Code::Numpad8),
    ("KP_9", Code::Numpad9),
    ("KP_Add", Code::NumpadAdd),
    ("KP_Subtract", Code::NumpadSubtract),
];

/// The letters and the digits, which keysyms name by their character.
const LETTER_CODES: [Code; 26] = [
    Code::KeyA,
    Code::KeyB,
    Code::KeyC,
    Code::KeyD,
    Code::KeyE,
    Code::KeyF,
    Code::KeyG,
    Code::KeyH,
    Code::KeyI,
    Code::KeyJ,
    Code::KeyK,
    Code::KeyL,
    Code::KeyM,
    Code::KeyN,
    Code::KeyO,
    Code::KeyP,
    Code::KeyQ,
    Code::KeyR,
    Code::KeyS,
    Code::KeyT,
    Code::KeyU,
    Code::KeyV,
    Code::KeyW,
    Code::KeyX,
    Code::KeyY,
    Code::KeyZ,
];
const DIGIT_CODES: [Code; 10] = [
    Code::Digit0,
    Code::Digit1,
    Code::Digit2,
    Code::Digit3,
    Code::Digit4,
    Code::Digit5,
    Code::Digit6,
    Code::Digit7,
    Code::Digit8,
    Code::Digit9,
];

/// The name of `code`'s X keysym, as the global shortcuts portal's
/// triggers and the tray menu's shortcuts write it, or `None` for a key that
/// is not named here.
pub(crate) fn keysym_of_code(code: Code) -> Option<String> {
    if let Some(position) = LETTER_CODES.iter().position(|letter_code| *letter_code == code) {
        return Some(char::from(b'a' + position as u8).to_string());
    }
    if let Some(position) = DIGIT_CODES.iter().position(|digit_code| *digit_code == code) {
        return Some(char::from(b'0' + position as u8).to_string());
    }
    KEYSYM_CODES.iter().find(|(_, keysym_code)| *keysym_code == code).map(|(keysym, _)| keysym.to_string())
}
