use cyrano_configuration::Language;

mod english;
mod french;
mod german;
mod italian;
mod lithuanian;
mod polish;
mod portuguese;
mod spanish;

use english::ENGLISH;
use french::FRENCH;
use german::GERMAN;
use italian::ITALIAN;
use lithuanian::LITHUANIAN;
use polish::POLISH;
use portuguese::PORTUGUESE;
use spanish::SPANISH;

/// The setup wizard's own text, in one language. Its controls say what the
/// settings window's pages say, from their own text.
pub(crate) struct SetupWizardText {
    /// The header's, and the window's title.
    pub(crate) title: &'static str,
    pub(crate) ai_provider_title: &'static str,
    pub(crate) microphone_title: &'static str,
    pub(crate) screen_recording_title: &'static str,
    pub(crate) preferences_title: &'static str,
    pub(crate) first_try_title: &'static str,
    /// The first instruction that grants screen recording.
    pub(crate) switch_on_in_system_settings: &'static str,
    /// Under Wayland, the page of the desktop's two dialogs, the shortcut's
    /// and the screen's: what to press in each, the button that brings them
    /// up, and what became of each, with what to press again.
    pub(crate) portal_permissions_title: &'static str,
    pub(crate) two_dialogs: &'static str,
    pub(crate) press_add: &'static str,
    pub(crate) choose_screen_then_share: &'static str,
    pub(crate) show_dialogs: &'static str,
    pub(crate) answer_dialogs: &'static str,
    pub(crate) shortcut_name: &'static str,
    pub(crate) shortcut_not_added: &'static str,
    /// What the bound shortcut does, after its keys, which replace `{keys}`.
    pub(crate) shortcut_keys_template: &'static str,
    pub(crate) screen_name: &'static str,
    pub(crate) screen_shared: &'static str,
    pub(crate) screen_not_shared: &'static str,
    pub(crate) other_screen_shared: &'static str,
    pub(crate) retry: &'static str,
    pub(crate) add_in_dialog: &'static str,
    pub(crate) share_in_dialog: &'static str,
    /// That GNOME Shell loads Cyrano's extension, which sees the clicks,
    /// only at the next login after its installation.
    pub(crate) log_in_again_title: &'static str,
    pub(crate) log_in_again: &'static str,
    /// GNOME's own words in its two dialogs, as GNOME translates them, which
    /// the page's drawings of the dialogs show and its instructions name,
    /// typos included. Where GNOME 50 and 51 differ, as in Polish, GNOME 50's,
    /// of Ubuntu 26.04 LTS.
    pub(crate) gnome_add_keyboard_shortcuts: &'static str,
    pub(crate) gnome_cancel: &'static str,
    pub(crate) gnome_add: &'static str,
    pub(crate) gnome_share_screen: &'static str,
    pub(crate) gnome_share: &'static str,
    pub(crate) gnome_remember_this_selection: &'static str,
    /// What the user does with the shortcut, which replaces `{shortcut}`,
    /// when it is held while speaking.
    pub(crate) push_to_talk_template: &'static str,
    /// The same, when it is pressed at the start and at the end.
    pub(crate) press_twice_template: &'static str,
    pub(crate) ask: &'static str,
    /// Under a function key, on macOS.
    pub(crate) fn_hint: &'static str,
    /// On Windows, under the first try's instruction when its key is a
    /// function key, which some laptops give only while Fn is held.
    pub(crate) laptop_fn_hint: &'static str,
    /// What the user asks in the first try: how to end the wizard, whose
    /// last button the guidance then points at.
    pub(crate) first_request: &'static str,
    pub(crate) back: &'static str,
    pub(crate) next: &'static str,
    pub(crate) finish: &'static str,
}

impl SetupWizardText {
    pub(crate) fn of(language: Language) -> &'static SetupWizardText {
        match language {
            Language::Italian => &ITALIAN,
            Language::English => &ENGLISH,
            Language::Lithuanian => &LITHUANIAN,
            Language::Spanish => &SPANISH,
            Language::French => &FRENCH,
            Language::German => &GERMAN,
            Language::Portuguese => &PORTUGUESE,
            Language::Polish => &POLISH,
        }
    }
}
