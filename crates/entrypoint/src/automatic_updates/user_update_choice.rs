use cyrano_ai_support_session::Phase;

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
    /// to install is downloaded at once, which the user does not notice. One
    /// that is ready installs as [`UserUpdateChoice::for_ready_update`] says.
    /// An information-only update, which Sparkle may not install, and which
    /// would only point the user at a page, is dismissed.
    pub(crate) fn for_found_update(information_only: bool, ready_to_install: bool, phase: &Phase) -> UserUpdateChoice {
        if information_only {
            UserUpdateChoice::Dismiss
        } else if ready_to_install {
            UserUpdateChoice::for_ready_update(phase)
        } else {
            UserUpdateChoice::Install
        }
    }

    /// The choice for an update that is ready to install: installed only
    /// while the desktop app is idle, since installing quits it.
    pub(crate) fn for_ready_update(phase: &Phase) -> UserUpdateChoice {
        if *phase == Phase::Idle { UserUpdateChoice::Install } else { UserUpdateChoice::Dismiss }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_ready_to_install_installs_while_the_desktop_app_is_idle() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_ready_update(&Phase::Idle);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn an_update_ready_to_install_waits_while_an_ai_support_session_runs() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_ready_update(&Phase::Transcribing);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }

    #[test]
    fn a_found_update_downloads_even_while_an_ai_support_session_runs() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(false, false, &Phase::Transcribing);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn a_found_update_ready_to_install_waits_while_an_ai_support_session_runs() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(false, true, &Phase::Transcribing);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }

    #[test]
    fn a_found_update_ready_to_install_installs_while_the_desktop_app_is_idle() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(false, true, &Phase::Idle);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Install);
    }

    #[test]
    fn an_information_only_update_is_dismissed() {
        // Exercise
        let user_update_choice = UserUpdateChoice::for_found_update(true, false, &Phase::Idle);

        // Verify
        assert_eq!(user_update_choice, UserUpdateChoice::Dismiss);
    }
}
