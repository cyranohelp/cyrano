use cyrano_configuration::Shortcut;
use cyrano_settings::{BoundTriggers, SettingsPage, SetupPage};

use crate::desktop_app_mode::DesktopAppMode;

/// The argument with which the desktop app runs the settings window in a process of
/// its own.
pub(crate) const SETTINGS_WINDOW_ARGUMENT: &str = "--settings-window";
/// Followed by a page's argument, the page on which the settings window opens.
pub(crate) const SETTINGS_PAGE_ARGUMENT: &str = "--settings-page";
/// The argument with which the desktop app runs the setup wizard in a process of
/// its own.
pub(crate) const SETUP_WIZARD_ARGUMENT: &str = "--setup-wizard";
/// Followed by a page's argument, the page on which the setup wizard
/// opens: given to the desktop app that a restart from the wizard starts, and to
/// the wizard's process.
pub(crate) const SETUP_PAGE_ARGUMENT: &str = "--setup-page";
/// Given to the desktop app that a restart starts, which waits for the previous one
/// to end instead of asking it to open its settings window.
pub(crate) const RESTARTED_ARGUMENT: &str = "--restarted";
/// Given to the settings window by a desktop app that may not record the screen,
/// which the system tells each process when it starts: the window, a newer
/// process, may be told otherwise, and must still offer the restart.
pub(crate) const SCREEN_RECORDING_DENIED_TO_DESKTOP_APP_ARGUMENT: &str = "--screen-recording-denied-to-desktop-app";
/// Followed by a shortcut, as the configuration file writes it, given to the
/// settings window when the shortcut of the desktop app that opened it does
/// not work: that it could not register, or, under Wayland, that the desktop
/// did not bind.
pub(crate) const UNREGISTERED_SHORTCUT_ARGUMENT: &str = "--unregistered-shortcut";
/// Followed by GNOME's description of the trigger that the desktop bound the
/// shortcut to, under Wayland, given to the settings
/// window by the desktop app that opened it.
pub(crate) const SHORTCUT_BOUND_TRIGGER_ARGUMENT: &str = "--shortcut-bound-trigger";

/// The command line, parsed.
pub(crate) struct DesktopAppArguments {
    pub(crate) desktop_app_mode: DesktopAppMode,
    /// The page on which the settings window opens, when it opens at start.
    pub(crate) settings_page: Option<SettingsPage>,
    /// The page on which the setup wizard opens, when it opens at start
    /// whatever the configuration.
    pub(crate) setup_page: Option<SetupPage>,
    pub(crate) restarted: bool,
    /// Whether the desktop app that opened the settings window may not record
    /// the screen.
    pub(crate) screen_recording_denied_to_desktop_app: bool,
    /// The shortcut of the desktop app that opened the settings window, if
    /// it does not work: not registered, or, under Wayland, not bound.
    pub(crate) unregistered_shortcut: Option<Shortcut>,
    /// The trigger that the desktop bound the shortcut of the desktop app
    /// that opened the settings window to.
    pub(crate) bound_triggers: BoundTriggers,
}

impl DesktopAppArguments {
    pub(crate) fn parse(arguments: &[String]) -> DesktopAppArguments {
        let has_argument = |wanted: &str| arguments.iter().any(|argument| argument == wanted);
        let desktop_app_mode = if has_argument(SETTINGS_WINDOW_ARGUMENT) {
            DesktopAppMode::SettingsWindow
        } else if has_argument(SETUP_WIZARD_ARGUMENT) {
            DesktopAppMode::SetupWizard
        } else if has_argument("--settings") {
            DesktopAppMode::Settings
        } else if has_argument("--demo") {
            DesktopAppMode::Demo
        } else {
            DesktopAppMode::DesktopApp
        };
        // An unknown page, as from a mistyped command line, opens the first.
        let value_of = |wanted: &str| {
            arguments.iter().position(|argument| argument == wanted).and_then(|position| arguments.get(position + 1))
        };
        let settings_page = value_of(SETTINGS_PAGE_ARGUMENT)
            .map(|page_argument| settings_page_of_argument(page_argument).unwrap_or_default());
        // Likewise, an unknown page opens the first.
        let setup_page = value_of(SETUP_PAGE_ARGUMENT)
            .map(|page_argument| setup_page_of_argument(page_argument).unwrap_or_default());
        // Only the desktop app writes it, from a shortcut that parsed.
        let unregistered_shortcut =
            value_of(UNREGISTERED_SHORTCUT_ARGUMENT).and_then(|shortcut_argument| shortcut_argument.parse().ok());
        DesktopAppArguments {
            desktop_app_mode,
            settings_page,
            setup_page,
            restarted: has_argument(RESTARTED_ARGUMENT),
            screen_recording_denied_to_desktop_app: has_argument(SCREEN_RECORDING_DENIED_TO_DESKTOP_APP_ARGUMENT),
            unregistered_shortcut,
            bound_triggers: BoundTriggers { shortcut: value_of(SHORTCUT_BOUND_TRIGGER_ARGUMENT).cloned() },
        }
    }
}

/// The page's name on the command line, with which the desktop app opens the
/// settings window on it.
pub(crate) fn settings_page_argument(settings_page: SettingsPage) -> &'static str {
    match settings_page {
        SettingsPage::AiProvider => "ai-provider",
        SettingsPage::Preferences => "preferences",
        SettingsPage::Memory => "memory",
        SettingsPage::Helpers => "helpers",
        SettingsPage::Permissions => "permissions",
        SettingsPage::Advanced => "advanced",
    }
}

/// The page named `argument` on the command line.
fn settings_page_of_argument(argument: &str) -> Option<SettingsPage> {
    SettingsPage::ALL.into_iter().find(|settings_page| settings_page_argument(*settings_page) == argument)
}

/// The setup page's name on the command line, with which the desktop app opens
/// the setup wizard on it.
pub(crate) fn setup_page_argument(setup_page: SetupPage) -> &'static str {
    match setup_page {
        SetupPage::AiProvider => "ai-provider",
        SetupPage::PortalPermissions => "portal-permissions",
        SetupPage::Microphone => "microphone",
        SetupPage::ScreenRecording => "screen-recording",
        SetupPage::ScreenRecordingGranted => "screen-recording-granted",
        SetupPage::Preferences => "preferences",
        SetupPage::FirstTry => "first-try",
    }
}

/// The setup page named `argument` on the command line.
fn setup_page_of_argument(argument: &str) -> Option<SetupPage> {
    SetupPage::ALL.into_iter().find(|setup_page| setup_page_argument(*setup_page) == argument)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_after_the_settings_page_argument_is_parsed() {
        // Setup SUT
        let arguments = vec!["--restarted".to_string(), "--settings-page".to_string(), "permissions".to_string()];

        // Exercise
        let desktop_app_arguments = DesktopAppArguments::parse(&arguments);

        // Verify
        assert_eq!(desktop_app_arguments.settings_page, Some(SettingsPage::Permissions));
    }

    #[test]
    fn every_page_is_parsed_from_its_argument() {
        for settings_page in SettingsPage::ALL {
            // Exercise
            let parsed_page = settings_page_of_argument(settings_page_argument(settings_page));

            // Verify
            assert_eq!(parsed_page, Some(settings_page));
        }
    }

    #[test]
    fn an_unknown_page_opens_the_first_page() {
        // Setup SUT
        let arguments = vec!["--settings-page".to_string(), "nowhere".to_string()];

        // Exercise
        let desktop_app_arguments = DesktopAppArguments::parse(&arguments);

        // Verify
        assert_eq!(desktop_app_arguments.settings_page, Some(SettingsPage::default()));
    }

    #[test]
    fn the_restarted_argument_marks_a_restarted_desktop_app() {
        // Setup SUT
        let arguments = vec!["--restarted".to_string()];

        // Exercise
        let desktop_app_arguments = DesktopAppArguments::parse(&arguments);

        // Verify
        assert!(desktop_app_arguments.restarted);
    }

    #[test]
    fn the_unregistered_shortcut_argument_gives_its_shortcut() {
        // Setup SUT
        let arguments =
            vec!["--settings-window".to_string(), "--unregistered-shortcut".to_string(), "Ctrl+F11".to_string()];

        // Exercise
        let desktop_app_arguments = DesktopAppArguments::parse(&arguments);

        // Verify
        assert_eq!(desktop_app_arguments.unregistered_shortcut, Some("Ctrl+F11".parse::<Shortcut>().unwrap()));
    }

    #[test]
    fn every_setup_page_is_parsed_from_its_argument() {
        for setup_page in SetupPage::ALL {
            // Exercise
            let parsed_page = setup_page_of_argument(setup_page_argument(setup_page));

            // Verify
            assert_eq!(parsed_page, Some(setup_page));
        }
    }

    #[test]
    fn the_page_after_the_setup_page_argument_is_parsed() {
        // Setup SUT
        let arguments = vec!["--restarted".to_string(), "--setup-page".to_string(), "preferences".to_string()];

        // Exercise
        let desktop_app_arguments = DesktopAppArguments::parse(&arguments);

        // Verify
        assert_eq!(desktop_app_arguments.setup_page, Some(SetupPage::Preferences));
    }

    #[test]
    fn the_bound_trigger_argument_gives_gnomes_description_of_the_trigger() {
        // Setup SUT
        let arguments =
            vec!["--settings-window".to_string(), "--shortcut-bound-trigger".to_string(), "Press F12".to_string()];

        // Exercise
        let desktop_app_arguments = DesktopAppArguments::parse(&arguments);

        // Verify
        assert_eq!(desktop_app_arguments.bound_triggers.shortcut.as_deref(), Some("Press F12"));
    }
}
