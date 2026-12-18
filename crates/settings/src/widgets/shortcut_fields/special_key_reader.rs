use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xinput::{self, ConnectionExt as _, EventMask, XIEventMask};
use x11rb::protocol::xproto::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;
use xkeysym::key;

/// The keys that the shortcut may take beyond those of a standard keyboard,
/// by their W3C code and their X11 keysym, as global-hotkey grabs them: the
/// keys that open an application, as a laptop's Calculator key, which some
/// laptops give in place of F12 unless Fn is held. Not the keys of the
/// volume, the media or the power, which the shortcut would take from every
/// application and from the system.
const SPECIAL_KEYS: [(&str, u32); 7] = [
    ("LaunchApp2", key::XF86_Calculator),
    ("LaunchMail", key::XF86_Mail),
    ("LaunchApp1", key::XF86_MyComputer),
    ("MediaSelect", key::XF86_AudioMedia),
    ("BrowserHome", key::XF86_HomePage),
    ("BrowserSearch", key::XF86_Search),
    ("BrowserFavorites", key::XF86_Favorites),
];

/// On X11, the presses of the special keys, which egui does not report:
/// XInput 2's raw key presses, while the shortcut field records. It keeps
/// nothing of the other keys pressed meanwhile.
pub(crate) struct SpecialKeyReader {
    connection: RustConnection,
    min_keycode: u8,
    keysyms_per_keycode: u8,
    /// The keyboard's keysyms, `keysyms_per_keycode` for each keycode from
    /// `min_keycode` on.
    keysyms: Vec<u32>,
}

impl SpecialKeyReader {
    pub(crate) fn open() -> Result<SpecialKeyReader, String> {
        let (connection, screen_number) = RustConnection::connect(None).map_err(describe)?;
        let root = connection.setup().roots[screen_number].root;
        let (min_keycode, max_keycode) = (connection.setup().min_keycode, connection.setup().max_keycode);
        let keyboard_mapping = connection
            .get_keyboard_mapping(min_keycode, max_keycode - min_keycode + 1)
            .map_err(describe)?
            .reply()
            .map_err(describe)?;
        // Raw events reach every client that asks for them, from version 2.1 on.
        connection.xinput_xi_query_version(2, 2).map_err(describe)?.reply().map_err(describe)?;
        connection
            .xinput_xi_select_events(
                root,
                &[EventMask {
                    deviceid: u16::from(xinput::Device::ALL_MASTER),
                    mask: vec![XIEventMask::RAW_KEY_PRESS],
                }],
            )
            .map_err(describe)?
            .check()
            .map_err(describe)?;
        Ok(SpecialKeyReader {
            connection,
            min_keycode,
            keysyms_per_keycode: keyboard_mapping.keysyms_per_keycode,
            keysyms: keyboard_mapping.keysyms,
        })
    }

    /// The W3C code of the last special key pressed since the last call, if
    /// any.
    pub(crate) fn pressed_code_name(&self) -> Option<&'static str> {
        let mut pressed_code_name = None;
        while let Ok(Some(event)) = self.connection.poll_for_event() {
            if let Some(keycode) = raw_key_press_keycode(event)
                && let Some(code_name) = self.code_name(keycode)
            {
                pressed_code_name = Some(code_name);
            }
        }
        pressed_code_name
    }

    /// The W3C code of the special key of `keycode`, by its first keysym.
    fn code_name(&self, keycode: u32) -> Option<&'static str> {
        let index = (keycode.checked_sub(u32::from(self.min_keycode))? as usize)
            .checked_mul(usize::from(self.keysyms_per_keycode))?;
        let keysym = *self.keysyms.get(index)?;
        SPECIAL_KEYS.iter().find(|(_, special_keysym)| *special_keysym == keysym).map(|(code_name, _)| *code_name)
    }
}

#[expect(clippy::wildcard_enum_match_arm, reason = "x11rb's events, of which only raw key presses matter here")]
fn raw_key_press_keycode(event: Event) -> Option<u32> {
    match event {
        Event::XinputRawKeyPress(raw_key_press_event) => Some(raw_key_press_event.detail),
        _other_event => None,
    }
}

fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_special_key_parses_as_a_shortcut() {
        // Exercise
        let unparsed_code_names: Vec<&str> = SPECIAL_KEYS
            .iter()
            .map(|(code_name, _)| *code_name)
            .filter(|code_name| code_name.parse::<cyrano_configuration::Shortcut>().is_err())
            .collect();

        // Verify
        assert_eq!(unparsed_code_names, Vec::<&str>::new());
    }

    #[test]
    fn every_special_key_has_a_name_on_its_key_cap() {
        // Exercise
        let unnamed_code_names: Vec<&str> = SPECIAL_KEYS
            .iter()
            .map(|(code_name, _)| *code_name)
            .filter(|code_name| {
                crate::text::SettingsText::of(cyrano_configuration::Language::English)
                    .preferences
                    .special_key_names
                    .name(code_name)
                    .is_none()
            })
            .collect();

        // Verify
        assert_eq!(unnamed_code_names, Vec::<&str>::new());
    }
}
