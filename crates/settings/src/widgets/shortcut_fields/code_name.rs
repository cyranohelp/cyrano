use eframe::egui::Key;

/// The W3C code name of `key`, or `None` for a key a shortcut cannot hold,
/// such as a modifier alone.
#[expect(clippy::wildcard_enum_match_arm, reason = "egui's keys, of which the others cannot be a shortcut's")]
pub(crate) fn code_name(key: Key) -> Option<String> {
    let name = match key {
        Key::A
        | Key::B
        | Key::C
        | Key::D
        | Key::E
        | Key::F
        | Key::G
        | Key::H
        | Key::I
        | Key::J
        | Key::K
        | Key::L
        | Key::M
        | Key::N
        | Key::O
        | Key::P
        | Key::Q
        | Key::R
        | Key::S
        | Key::T
        | Key::U
        | Key::V
        | Key::W
        | Key::X
        | Key::Y
        | Key::Z => format!("Key{}", key.name()),
        Key::Num0
        | Key::Num1
        | Key::Num2
        | Key::Num3
        | Key::Num4
        | Key::Num5
        | Key::Num6
        | Key::Num7
        | Key::Num8
        | Key::Num9 => format!("Digit{}", key.name()),
        Key::F1
        | Key::F2
        | Key::F3
        | Key::F4
        | Key::F5
        | Key::F6
        | Key::F7
        | Key::F8
        | Key::F9
        | Key::F10
        | Key::F11
        | Key::F12
        | Key::F13
        | Key::F14
        | Key::F15
        | Key::F16
        | Key::F17
        | Key::F18
        | Key::F19
        | Key::F20 => key.name().to_string(),
        Key::Space => "Space".to_string(),
        Key::Enter => "Enter".to_string(),
        Key::Tab => "Tab".to_string(),
        Key::Backspace => "Backspace".to_string(),
        Key::Delete => "Delete".to_string(),
        Key::Insert => "Insert".to_string(),
        Key::Home => "Home".to_string(),
        Key::End => "End".to_string(),
        Key::PageUp => "PageUp".to_string(),
        Key::PageDown => "PageDown".to_string(),
        Key::ArrowUp => "ArrowUp".to_string(),
        Key::ArrowDown => "ArrowDown".to_string(),
        Key::ArrowLeft => "ArrowLeft".to_string(),
        Key::ArrowRight => "ArrowRight".to_string(),
        Key::Minus => "Minus".to_string(),
        Key::Equals => "Equal".to_string(),
        Key::Comma => "Comma".to_string(),
        Key::Period => "Period".to_string(),
        Key::Slash => "Slash".to_string(),
        Key::Backslash => "Backslash".to_string(),
        Key::Semicolon => "Semicolon".to_string(),
        Key::Quote => "Quote".to_string(),
        Key::Backtick => "Backquote".to_string(),
        Key::OpenBracket => "BracketLeft".to_string(),
        Key::CloseBracket => "BracketRight".to_string(),
        _ => return None,
    };
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_is_not_a_shortcut_key() {
        // Exercise
        let code = code_name(Key::Escape);

        // Verify
        assert_eq!(code, None);
    }
}
