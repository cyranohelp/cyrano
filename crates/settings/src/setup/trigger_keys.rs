/// GNOME's "Press %s", in the desktop app's languages, as GNOME 50 and 51
/// translate it: GNOME describes a trigger so in the desktop session's
/// language.
const GNOME_PRESS_PREFIXES: [&str; 8] =
    ["Press ", "Premere ", "Spauskite ", "Pulse ", "Appuyer sur ", "Drücken Sie ", "Premir ", "Proszę nacisnąć "];

/// The keys of the trigger that GNOME describes as `trigger_description`,
/// such as `Press <Shift>F12`, written as the shortcut fields write them,
/// `Shift+F12`. A description of another shape, as of two triggers or in
/// another language, stays as GNOME wrote it.
pub(crate) fn trigger_keys(trigger_description: &str) -> String {
    let Some(accelerator) = GNOME_PRESS_PREFIXES.iter().find_map(|prefix| trigger_description.strip_prefix(prefix))
    else {
        return trigger_description.to_string();
    };
    if accelerator.is_empty() || accelerator.contains(char::is_whitespace) {
        return trigger_description.to_string();
    }
    let mut keys = Vec::new();
    let mut rest = accelerator;
    while let Some(modifier_and_rest) = rest.strip_prefix('<') {
        let Some((modifier, after)) = modifier_and_rest.split_once('>') else {
            return trigger_description.to_string();
        };
        keys.push(match modifier {
            "Control" | "Ctrl" | "Primary" => "Ctrl".to_string(),
            "Mod1" => "Alt".to_string(),
            other => other.to_string(),
        });
        rest = after;
    }
    let mut key_characters = rest.chars();
    keys.push(match (key_characters.next(), key_characters.next()) {
        (Some(letter), None) => letter.to_uppercase().to_string(),
        _ => rest.to_string(),
    });
    keys.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_function_key_with_shift_in_italian_is_written_as_the_shortcut_fields_write_it() {
        // Exercise and verify
        assert_eq!(trigger_keys("Premere <Shift>F12"), "Shift+F12");
    }

    #[test]
    fn a_letter_with_control_and_alt_is_written_in_capitals_after_its_modifiers() {
        // Exercise and verify
        assert_eq!(trigger_keys("Press <Control><Alt>h"), "Ctrl+Alt+H");
    }

    #[test]
    fn a_description_of_two_triggers_stays_as_gnome_wrote_it() {
        // Exercise and verify
        assert_eq!(trigger_keys("Press F12 or F11"), "Press F12 or F11");
    }

    #[test]
    fn a_description_in_another_language_stays_as_gnome_wrote_it() {
        // Exercise and verify
        assert_eq!(trigger_keys("Tryk på F12"), "Tryk på F12");
    }
}
