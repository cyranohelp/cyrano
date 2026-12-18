use global_hotkey::hotkey::{HotKey, Modifiers};

use crate::keysym_of_code::keysym_of_code;

/// The modifiers as the portal's triggers write them, after the XDG
/// shortcuts specification.
const PORTAL_MODIFIERS: [(Modifiers, &str); 4] =
    [(Modifiers::CONTROL, "CTRL"), (Modifiers::ALT, "ALT"), (Modifiers::SHIFT, "SHIFT"), (Modifiers::META, "LOGO")];

/// `hot_key` as the global shortcuts portal's preferred trigger, such as
/// `SHIFT+F12` or `CTRL+ALT+h`, or `None` for a key that it has no keysym
/// for: the desktop then asks the user for one.
pub(crate) fn preferred_trigger(hot_key: HotKey) -> Option<String> {
    let keysym = keysym_of_code(hot_key.key)?;
    let modifier_names = PORTAL_MODIFIERS.iter().filter(|(modifier, _)| hot_key.mods.contains(*modifier));
    Some(modifier_names.map(|(_, name)| *name).chain(std::iter::once(keysym.as_str())).collect::<Vec<_>>().join("+"))
}

#[cfg(test)]
mod tests {
    use global_hotkey::hotkey::Code;

    use super::*;

    #[test]
    fn a_function_key_with_shift_is_written_with_the_specifications_modifier_name() {
        // Exercise
        let trigger = preferred_trigger(HotKey::new(Some(Modifiers::SHIFT), Code::F12));

        // Verify
        assert_eq!(trigger.as_deref(), Some("SHIFT+F12"));
    }

    #[test]
    fn a_letter_is_written_as_its_lowercase_keysym_after_its_modifiers() {
        // Exercise
        let trigger = preferred_trigger(HotKey::new(Some(Modifiers::ALT | Modifiers::CONTROL), Code::KeyH));

        // Verify
        assert_eq!(trigger.as_deref(), Some("CTRL+ALT+h"));
    }

    #[test]
    fn super_is_written_as_logo() {
        // Exercise
        let trigger = preferred_trigger(HotKey::new(Some(Modifiers::META), Code::Space));

        // Verify
        assert_eq!(trigger.as_deref(), Some("LOGO+space"));
    }

    #[test]
    fn a_key_without_a_keysym_has_no_preferred_trigger() {
        // Exercise
        let trigger = preferred_trigger(HotKey::new(None, Code::AudioVolumeUp));

        // Verify
        assert_eq!(trigger, None);
    }
}
