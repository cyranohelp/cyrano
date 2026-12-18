//! What the panel shows of helper calls and remote support sessions, in each
//! language. `{name}` stands for the helper's name. Lithuanian and Polish keep
//! the name in the nominative, which they cannot decline. The languages
//! address the user as the user interface does.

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
/// The remote support session's fixed text in one language.
pub(crate) struct RemoteSupportSessionText {
    /// Above the helper's name while their helper call rings.
    pub(crate) remote_support: &'static str,
    /// The remote support session that could not connect after the user
    /// answered: the helper may call again.
    pub(crate) not_connected_title: &'static str,
    pub(crate) not_connected_hint_template: &'static str,
    /// Under the helper's name, on one line, while they are connected.
    pub(crate) sees_screen: &'static str,
    pub(crate) ended_title: &'static str,
    pub(crate) ended_hint_template: &'static str,
    /// The pill that ends the remote support session.
    pub(crate) end: &'static str,
    /// The pill that shows the user's microphone on, and turns it off.
    pub(crate) microphone_on: &'static str,
    /// The pill that shows it off, and turns it on.
    pub(crate) microphone_off: &'static str,
    /// Under "remote support", beside the helper's photo, while their
    /// helper call rings.
    pub(crate) helper_call_title_template: &'static str,
    pub(crate) helper_call_hint_template: &'static str,
    /// The missed call: the user calls the helper back by phone.
    pub(crate) missed_call_title_template: &'static str,
    pub(crate) missed_call_hint_template: &'static str,
    /// The pills of the helper call that rings.
    pub(crate) decline: &'static str,
    pub(crate) answer: &'static str,
}

impl RemoteSupportSessionText {
    /// `template` with `name` in place of `{name}`.
    pub(crate) fn with_name(template: &str, name: &str) -> String {
        template.replace("{name}", name)
    }
}
