use cyrano_ai_support_session::Command;
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};

use crate::ShortcutMode;

/// The shortcut registered with the system, and how it works: what the
/// handler of the shortcut's events reads, on the system's thread, at every
/// event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ListenedShortcut {
    /// `None` while the shortcut is not asked for, or since its
    /// registration failed.
    pub(crate) registered_shortcut: Option<HotKey>,
    pub(crate) shortcut_mode: ShortcutMode,
}

impl ListenedShortcut {
    /// The command of `global_hot_key_event`, while the desktop app is
    /// `listening` or not.
    pub(crate) fn command(&self, global_hot_key_event: GlobalHotKeyEvent, listening: bool) -> Option<Command> {
        // An event sent before a change may name a key the change has
        // unregistered since.
        if Some(global_hot_key_event.id) != self.registered_shortcut.map(|shortcut| shortcut.id()) {
            return None;
        }
        shortcut_command(self.shortcut_mode, global_hot_key_event.state, listening)
    }
}

/// The command for the shortcut's `hot_key_state` in `shortcut_mode`, while
/// the desktop app is `listening` or not.
pub(crate) fn shortcut_command(
    shortcut_mode: ShortcutMode,
    hot_key_state: HotKeyState,
    listening: bool,
) -> Option<Command> {
    match (shortcut_mode, hot_key_state) {
        (ShortcutMode::PushToTalk, HotKeyState::Pressed) => Some(Command::StartAiSupportSession),
        (ShortcutMode::PushToTalk, HotKeyState::Released) => Some(Command::FinishSpeaking),
        (ShortcutMode::PressTwice, HotKeyState::Pressed) if listening => Some(Command::FinishSpeaking),
        (ShortcutMode::PressTwice, HotKeyState::Pressed) => Some(Command::StartAiSupportSession),
        (ShortcutMode::PressTwice, HotKeyState::Released) => None,
    }
}

#[cfg(test)]
mod tests {
    use global_hotkey::hotkey::Code;

    use super::*;

    #[test]
    fn the_registered_shortcut_pressed_in_push_to_talk_mode_starts_an_ai_support_session() {
        // Setup SUT
        let f12 = HotKey::new(None, Code::F12);
        let listened_shortcut =
            ListenedShortcut { registered_shortcut: Some(f12), shortcut_mode: ShortcutMode::PushToTalk };

        // Exercise
        let command = listened_shortcut.command(GlobalHotKeyEvent { id: f12.id(), state: HotKeyState::Pressed }, false);

        // Verify
        assert_eq!(command, Some(Command::StartAiSupportSession));
    }

    #[test]
    fn a_key_that_is_no_longer_registered_gives_no_command() {
        // Setup SUT
        let f10 = HotKey::new(None, Code::F10);
        let f11 = HotKey::new(None, Code::F11);
        let listened_shortcut =
            ListenedShortcut { registered_shortcut: Some(f11), shortcut_mode: ShortcutMode::PushToTalk };

        // Exercise
        let command = listened_shortcut.command(GlobalHotKeyEvent { id: f10.id(), state: HotKeyState::Pressed }, false);

        // Verify
        assert_eq!(command, None);
    }

    #[test]
    fn in_press_twice_mode_pressing_the_shortcut_while_listening_ends_the_speech() {
        // Exercise
        let command = shortcut_command(ShortcutMode::PressTwice, HotKeyState::Pressed, true);

        // Verify
        assert_eq!(command, Some(Command::FinishSpeaking));
    }

    #[test]
    fn in_press_twice_mode_pressing_the_shortcut_otherwise_starts_an_ai_support_session() {
        // Exercise
        let command = shortcut_command(ShortcutMode::PressTwice, HotKeyState::Pressed, false);

        // Verify
        assert_eq!(command, Some(Command::StartAiSupportSession));
    }

    #[test]
    fn in_press_twice_mode_releasing_the_shortcut_does_nothing() {
        // Exercise
        let command = shortcut_command(ShortcutMode::PressTwice, HotKeyState::Released, true);

        // Verify
        assert_eq!(command, None);
    }

    #[test]
    fn in_push_to_talk_mode_releasing_the_shortcut_ends_the_speech() {
        // Exercise
        let command = shortcut_command(ShortcutMode::PushToTalk, HotKeyState::Released, true);

        // Verify
        assert_eq!(command, Some(Command::FinishSpeaking));
    }
}
