use crate::helpers::key_received_date::KeyReceivedDate;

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

/// The support app's address, the same in every language.
pub(crate) const SUPPORT_APP_ADDRESS: &str = "support.cyrano.help";

/// The helpers page: the helpers, "aiutanti", whom the user
/// trusts with remote support sessions, adding them and giving each their
/// support key by pairing. `{name}` stands for the helper's name.
pub(crate) struct HelpersPageText {
    /// The support app's code page quotes it in its instructions, in
    /// `packages/support-app/src/texts`: change both together.
    pub(crate) title: &'static str,
    pub(crate) introduction: &'static str,
    /// Above the user's own row.
    pub(crate) your_profile: &'static str,
    /// The user's name field's hint, while it is empty.
    pub(crate) your_name_hint: &'static str,
    /// When a pairing is asked for before the user saved their name.
    pub(crate) name_needed: &'static str,
    pub(crate) your_profile_save_failed: &'static str,
    /// Above the helpers' rows.
    pub(crate) your_helpers: &'static str,
    /// The support app's code page quotes it in its instructions, in
    /// `packages/support-app/src/texts`: change both together.
    pub(crate) add_helper: &'static str,
    /// The name field's hint, while it is empty.
    pub(crate) name_hint: &'static str,
    /// The photo tile's tooltip, without a photo or with one.
    pub(crate) choose_photo: &'static str,
    pub(crate) change_photo: &'static str,
    /// The name of the file dialog's filter.
    pub(crate) pictures: &'static str,
    /// The support app's code page quotes it in its instructions, in
    /// `packages/support-app/src/texts`: change both together.
    pub(crate) generate_pairing_code: &'static str,
    pub(crate) save: &'static str,
    pub(crate) cancel: &'static str,
    pub(crate) close: &'static str,
    pub(crate) no_key_yet: &'static str,
    /// Under the name, while the pairing code shows: one word, short enough
    /// for the row's top line beside the code and the "Close" button.
    pub(crate) waiting: &'static str,
    /// Under the row's top line, while the pairing code shows: where the
    /// helper types it, how long it lasts, and that the user gives it to no
    /// one who called them, as phone scams ask for such codes. `{address}`
    /// stands for `SUPPORT_APP_ADDRESS`, which the row writes in bold.
    pub(crate) pairing_instruction_template: &'static str,
    pub(crate) key_received: &'static str,
    /// The tooltips of the icon buttons.
    pub(crate) edit_template: &'static str,
    pub(crate) remove_template: &'static str,
    pub(crate) photo_unreadable: &'static str,
    pub(crate) save_failed: &'static str,
    pub(crate) pairing_failed: &'static str,
    /// When the pairing code ran out of time.
    pub(crate) pairing_expired: &'static str,
    /// When a wrong pairing code was typed, or the support app left before
    /// receiving the key: the desktop app cannot tell which, so it says both,
    /// and blames no one.
    pub(crate) wrong_pairing_code: &'static str,
    pub(crate) remove_failed: &'static str,
    pub(crate) load_problem: &'static str,
    /// Under a ready helper's name: since when they have their key.
    /// The year shows only when it is not the current one.
    pub(crate) key_since: fn(KeyReceivedDate, show_year: bool) -> String,
}

pub(super) fn month_name(months: &[&'static str; 12], key_received_date: KeyReceivedDate) -> &'static str {
    months[key_received_date.month as usize - 1]
}
