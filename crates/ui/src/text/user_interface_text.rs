//! Everything the user interface shows, in each language. Italian and Spanish address the user with "tu" and
//! "tú"; Lithuanian, French, German and Portuguese with the polite form, as is
//! natural towards an older person; Polish with the informal imperative, as
//! Polish software does.

use cyrano_ai_support_session::Language;

use crate::text::remote_support_session_text::RemoteSupportSessionText;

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

/// The user interface's fixed text in one language.
pub(crate) struct UserInterfaceText {
    /// The window titles, which a taskbar may show.
    pub(crate) panel_title: &'static str,
    pub(crate) overlay_title: &'static str,
    /// The tray icon's name, which a notification area may show in its
    /// settings, on Linux.
    #[cfg_attr(
        not(target_os = "linux"),
        expect(
            dead_code,
            reason = "macOS's menu bar would show a title beside the icon, which it shows alone, and Windows's \
                      notification area names an icon by its tooltip"
        )
    )]
    pub(crate) tray_icon_title: &'static str,
    /// Shown when the pointer rests on the tray icon.
    pub(crate) tray_icon_tooltip: &'static str,
    pub(crate) tray_menu_start_ai_support_session: &'static str,
    pub(crate) tray_menu_open_settings: &'static str,
    pub(crate) tray_menu_quit: &'static str,
    /// The tray menu's item, while an update waits for the user's yes, that
    /// installs it, as the update offer's "Install now".
    pub(crate) tray_menu_install_update: &'static str,
    pub(crate) cancel: &'static str,
    pub(crate) close: &'static str,
    pub(crate) retry: &'static str,
    pub(crate) listening_title: &'static str,
    pub(crate) listening_hint: &'static str,
    pub(crate) finished_speaking: &'static str,
    pub(crate) looking_title: &'static str,
    pub(crate) checking_title: &'static str,
    pub(crate) transcribing: &'static str,
    /// They take turns while the desktop app looks at the screen.
    pub(crate) looking_lines: &'static [&'static str],
    pub(crate) checking_lines: &'static [&'static str],
    /// In place of the lines of looking and checking, once the user clicked
    /// meanwhile, which the click did not reach.
    pub(crate) still_looking: &'static str,
    /// The AI support session defines it, since a manual step's spoken hint names it.
    pub(crate) next: &'static str,
    /// The band of a caution of the Scam level.
    pub(crate) likely_scam: &'static str,
    /// Under a long indication's text, which page is shown: the page's
    /// number in place of `{page}`, and how many there are in place of
    /// `{page_count}`.
    pub(crate) page_of_template: &'static str,
    /// The button that shows a long indication's next page, and the one
    /// that goes back to its first from its last.
    pub(crate) next_page: &'static str,
    pub(crate) first_page: &'static str,
    pub(crate) done: &'static str,
    pub(crate) not_heard: &'static str,
    pub(crate) not_heard_hint: &'static str,
    pub(crate) cannot_help: &'static str,
    pub(crate) cannot_help_hint: &'static str,
    pub(crate) problem: &'static str,
    pub(crate) problem_hint: &'static str,
    /// The problems of the screen that the user did not let the desktop app
    /// see, and how to let it, with the Retry pill's label and the label of
    /// the Share button of GNOME's "Share Screen" dialog, as GNOME translates
    /// it.
    pub(crate) screen_not_shared: &'static str,
    pub(crate) screen_not_shared_hint: &'static str,
    pub(crate) other_screen_shared: &'static str,
    pub(crate) other_screen_shared_hint: &'static str,
    /// The problems that trying again cannot fix, and what to do instead.
    pub(crate) allowance_exhausted: &'static str,
    pub(crate) allowance_exhausted_hint: &'static str,
    pub(crate) desktop_app_outdated: &'static str,
    pub(crate) desktop_app_outdated_hint: &'static str,
    /// The panel's offer of the update that waits for the user's yes, with
    /// no hint, and its pills.
    pub(crate) update_offer_title: &'static str,
    pub(crate) install_update: &'static str,
    pub(crate) postpone_update: &'static str,
    pub(crate) signed_out: &'static str,
    pub(crate) signed_out_hint: &'static str,
    pub(crate) no_plan: &'static str,
    pub(crate) no_plan_hint: &'static str,
    pub(crate) conversation_expired: &'static str,
    pub(crate) conversation_expired_hint: &'static str,
    pub(crate) provider_key_refused: &'static str,
    pub(crate) provider_key_refused_hint: &'static str,
    pub(crate) reasoning_level_refused: &'static str,
    /// With the names that the settings window gives its AI provider page,
    /// its heading of the provider options and their reasoning level's row.
    pub(crate) reasoning_level_refused_hint: &'static str,
    pub(crate) remote_support_session: &'static RemoteSupportSessionText,
}

impl UserInterfaceText {
    pub(crate) fn of(language: Language) -> &'static UserInterfaceText {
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
