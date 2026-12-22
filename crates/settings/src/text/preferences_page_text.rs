mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

pub(crate) use english::ENGLISH;
pub(crate) use french::FRENCH;
pub(crate) use german::GERMAN;
pub(crate) use italian::ITALIAN;
pub(crate) use lithuanian::LITHUANIAN;
pub(crate) use polish::POLISH;
pub(crate) use portuguese::PORTUGUESE;
pub(crate) use spanish::SPANISH;

use crate::text::SpecialKeyNames;
/// The preferences page: the language, the shortcut, the voice, the sound
/// effects, start at login and, on macOS, how updates install.
pub(crate) struct PreferencesPageText {
    pub(crate) title: &'static str,
    pub(crate) language_label: &'static str,
    /// The system's language replaces `{language}`.
    pub(crate) language_auto_template: &'static str,
    /// The shortcut that asks for help, named as the tray menu's item.
    pub(crate) shortcut_label: &'static str,
    pub(crate) shortcut_click_to_change: &'static str,
    pub(crate) shortcut_press_new_key: &'static str,
    pub(crate) special_key_names: SpecialKeyNames,
    /// Under a function key, on macOS.
    pub(crate) shortcut_fn_hint: &'static str,
    /// On Windows, under a shortcut of a function key, which some laptops
    /// give only while Fn is held.
    pub(crate) shortcut_laptop_fn_hint: &'static str,
    /// Under a shortcut that does not work: that the desktop app could not
    /// register, or, under Wayland, that the desktop did not bind.
    pub(crate) shortcut_unregistered: &'static str,
    /// Under Wayland, under the shortcut that GNOME bound: where GNOME's
    /// Settings change it, in GNOME's own words: GNOME 50's where GNOME 51
    /// names them otherwise, as Polish's "Apps".
    pub(crate) bound_shortcut_note: &'static str,
    pub(crate) shortcut_mode_label: &'static str,
    pub(crate) push_to_talk: &'static str,
    pub(crate) press_twice: &'static str,
    pub(crate) read_aloud_label: &'static str,
    pub(crate) read_aloud_switch: &'static str,
    pub(crate) sound_effects_label: &'static str,
    pub(crate) sound_effects_switch: &'static str,
    pub(crate) start_at_login_label: &'static str,
    pub(crate) start_at_login_switch: &'static str,
    /// On macOS, how a newer release installs: by itself, or once the user
    /// says yes in the panel.
    pub(crate) update_installation_label: &'static str,
    pub(crate) automatic_updates: &'static str,
    pub(crate) updates_asked_first: &'static str,
}
