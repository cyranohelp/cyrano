use std::fmt;
use std::str::FromStr;

use keyboard_types::{Code, Modifiers};
use serde::{Deserialize, Serialize};

/// The modifiers a shortcut may hold, in the order they are written, each with
/// its name in the configuration file and the other names it accepts.
const MODIFIER_NAMES: [(Modifiers, &str, &[&str]); 4] = [
    (Modifiers::CONTROL, "Ctrl", &["control"]),
    (Modifiers::ALT, "Alt", &["option"]),
    (Modifiers::SHIFT, "Shift", &[]),
    (Modifiers::META, "Super", &["meta", "cmd", "command"]),
];

/// A key combination that works from anywhere: the one that asks for help,
/// which starts an AI support session. Written as modifiers and a key joined
/// by `+`, such as `F12` or `Ctrl+Alt+KeyH`. The key is a W3C
/// `KeyboardEvent.code` name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Shortcut {
    pub modifiers: Modifiers,
    pub code: Code,
}

impl Shortcut {
    /// The shortcut that asks for help, unless the configuration sets one:
    /// one key, easy to hold while speaking, that applications seldom take.
    /// F12 opens only the browsers' developer tools.
    #[cfg(not(windows))]
    pub const DEFAULT: Shortcut = Shortcut { modifiers: Modifiers::empty(), code: Code::F12 };
    /// On Windows, F8: Windows reserves F12 for debuggers, and Microsoft says
    /// not to register it as a shortcut. The keys next to it are taken: F11
    /// makes the browsers and Explorer full screen, F10 opens the menu bar of
    /// Windows's own applications, and Shift+F10 the context menu, and F9
    /// toggles Firefox's Reader View; F8 is free in the browsers, Explorer
    /// and Windows itself.
    #[cfg(windows)]
    pub const DEFAULT: Shortcut = Shortcut { modifiers: Modifiers::empty(), code: Code::F8 };
}

impl FromStr for Shortcut {
    type Err = String;

    fn from_str(text: &str) -> Result<Shortcut, String> {
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let key_name = parts.pop().unwrap_or_default();
        let mut modifiers = Modifiers::empty();
        for modifier_name in parts {
            let modifier = MODIFIER_NAMES
                .iter()
                .find(|(_, name, other_names)| {
                    name.eq_ignore_ascii_case(modifier_name)
                        || other_names.iter().any(|other_name| other_name.eq_ignore_ascii_case(modifier_name))
                })
                .map(|(modifier, _, _)| *modifier)
                .ok_or(format!("{modifier_name:?} in the shortcut {text:?} is not Ctrl, Alt, Shift or Super."))?;
            modifiers |= modifier;
        }
        let code = match Code::from_str(key_name) {
            Ok(Code::Unidentified) | Err(_) => {
                return Err(format!(
                    "{key_name:?} in the shortcut {text:?} is not a key name such as F12, Space or KeyH."
                ));
            }
            Ok(code) => code,
        };
        Ok(Shortcut { modifiers, code })
    }
}

impl TryFrom<String> for Shortcut {
    type Error = String;

    fn try_from(text: String) -> Result<Shortcut, String> {
        text.parse()
    }
}

impl From<Shortcut> for String {
    fn from(shortcut: Shortcut) -> String {
        shortcut.to_string()
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (modifier, name, _) in MODIFIER_NAMES {
            if self.modifiers.contains(modifier) {
                write!(formatter, "{name}+")?;
            }
        }
        write!(formatter, "{}", self.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lone_function_key_parses_without_modifiers() {
        // Exercise
        let shortcut = "F12".parse::<Shortcut>();

        // Verify
        assert_eq!(shortcut, Ok(Shortcut { modifiers: Modifiers::empty(), code: Code::F12 }));
    }

    #[test]
    fn modifier_names_are_read_in_any_case_and_with_their_other_names() {
        // Exercise
        let shortcut = "control + OPTION+cmd+KeyH".parse::<Shortcut>();

        // Verify
        assert_eq!(
            shortcut,
            Ok(Shortcut { modifiers: Modifiers::CONTROL | Modifiers::ALT | Modifiers::META, code: Code::KeyH })
        );
    }

    #[test]
    fn a_shortcut_is_written_with_its_modifiers_in_a_fixed_order() {
        // Exercise
        let text = Shortcut { modifiers: Modifiers::META | Modifiers::CONTROL, code: Code::Space }.to_string();

        // Verify
        assert_eq!(text, "Ctrl+Super+Space");
    }

    #[test]
    fn an_unknown_modifier_is_an_error() {
        // Exercise
        let shortcut = "Hyper+F12".parse::<Shortcut>();

        // Verify
        assert!(shortcut.is_err());
    }

    #[test]
    fn an_unknown_key_is_an_error() {
        // Exercise
        let shortcut = "Ctrl+H".parse::<Shortcut>();

        // Verify
        assert!(shortcut.is_err());
    }

    #[test]
    fn an_empty_text_is_an_error() {
        // Exercise
        let shortcut = "".parse::<Shortcut>();

        // Verify
        assert!(shortcut.is_err());
    }
}
