use cyrano_ai_support_session::{Phase, Problem};

/// Sparkle's `SPUUserUpdateChoice`, with its values: what the user driver
/// answers when Sparkle shows it an update. Its third choice, skipping a
/// version for good, is never made.
#[repr(isize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UserUpdateChoice {
    /// Downloads the update, or installs it, which quits the desktop app and
    /// starts the new one.
    Install = 1,
    /// Leaves the update until Sparkle's next check. Sparkle keeps what it
    /// has downloaded, and installs an update that is ready if the desktop
    /// app ends first.
    Dismiss = 2,
}

impl UserUpdateChoice {
    /// The choice for an update that Sparkle found. An update not yet ready
    /// to install is downloaded at once, which the user does not notice,
    /// unless the settings window or the setup wizard is open: Sparkle's
    /// installer would then wait for the first process of the app that it
    /// finds to end, which may be that window's, and replace the app under
    /// the running desktop app. One that is ready installs as
    /// [`UserUpdateChoice::for_ready_update`] says. An information-only
    /// update, which Sparkle may not install, and which would only point the
    /// user at a page, is dismissed.
    pub(crate) fn for_found_update(
        information_only: bool,
        ready_to_install: bool,
        phase: &Phase,
        settings_window_or_setup_wizard_open: bool,
    ) -> UserUpdateChoice {
        if information_only {
            UserUpdateChoice::Dismiss
        } else if ready_to_install || settings_window_or_setup_wizard_open {
            UserUpdateChoice::for_ready_update(phase, settings_window_or_setup_wizard_open)
        } else {
            UserUpdateChoice::Install
        }
    }

    /// The choice for an update that is ready to install: installed only
    /// while the desktop app is idle, offers the update, which the user's
    /// yes may answer before the AI support session publishes idle, or shows
    /// that the server no longer serves it, which only the update can end,
    /// and neither the settings window nor the setup wizard is open, since
    /// installing quits every process of the app.
    pub(crate) fn for_ready_update(phase: &Phase, settings_window_or_setup_wizard_open: bool) -> UserUpdateChoice {
        let interruptible = *phase == Phase::Idle
            || *phase == Phase::UpdateOffer
            || *phase == Phase::Problem { problem: Problem::DesktopAppOutdated };
        if interruptible && !settings_window_or_setup_wizard_open {
            UserUpdateChoice::Install
        } else {
            UserUpdateChoice::Dismiss
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_ready_to_install_installs_while_the_desktop_app_is_idle() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_ready_update(&Phase::Idle, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn an_update_ready_to_install_waits_while_an_ai_support_session_runs() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_ready_update(&Phase::Transcribing, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }

    #[test]
    fn an_update_ready_to_install_installs_while_the_desktop_app_shows_that_it_is_outdated() {
        // Exercise
        let user_update_choice =
            UserUpdateChoice::for_ready_update(&Phase::Problem { problem: Problem::DesktopAppOutdated }, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn an_update_ready_to_install_installs_while_the_panel_offers_it() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_ready_update(&Phase::UpdateOffer, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn an_update_ready_to_install_waits_while_the_settings_window_is_open() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_ready_update(&Phase::Idle, true);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }

    #[test]
    fn a_found_update_downloads_even_while_an_ai_support_session_runs() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(false, false, &Phase::Transcribing, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn a_found_update_is_not_downloaded_while_the_setup_wizard_is_open() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(false, false, &Phase::Idle, true);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }

    #[test]
    fn a_found_update_ready_to_install_waits_while_an_ai_support_session_runs() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(false, true, &Phase::Transcribing, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }

    #[test]
    fn a_found_update_ready_to_install_installs_while_the_desktop_app_is_idle() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(false, true, &Phase::Idle, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn an_information_only_update_is_dismissed() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(true, false, &Phase::Idle, false);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }
}
