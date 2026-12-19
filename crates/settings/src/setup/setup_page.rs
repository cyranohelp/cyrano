/// One page of the setup wizard, in the order the user meets them going
/// forward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SetupPage {
    #[default]
    AiProvider,
    /// Under Wayland, in place of the system's permissions: the desktop's
    /// dialogs of the shortcuts and the screen.
    PortalPermissions,
    /// Only on a system with permissions to grant, like the two after it.
    Microphone,
    /// What grants screen recording: System Settings, then a restart.
    ScreenRecording,
    /// Screen recording granted, shown only going back, or when it already
    /// was: the restart goes on to the preferences.
    ScreenRecordingGranted,
    Preferences,
    FirstTry,
}

/// The pages that grant the permissions, which the system decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PermissionPages {
    /// None, where nothing asks, as on X11.
    Absent,
    /// The system's, on macOS, with whether this process may record the
    /// screen.
    System { screen_recording: bool },
    /// The system's microphone alone, on Windows, which asks no permission
    /// to record the screen.
    Microphone,
    /// The desktop portal's, under Wayland.
    Portal,
}

impl SetupPage {
    /// Every page, in the order the user meets them going forward.
    pub const ALL: [SetupPage; 7] = [
        SetupPage::AiProvider,
        SetupPage::PortalPermissions,
        SetupPage::Microphone,
        SetupPage::ScreenRecording,
        SetupPage::ScreenRecordingGranted,
        SetupPage::Preferences,
        SetupPage::FirstTry,
    ];

    /// The page's place in the header's progress, from 1, with the pages of
    /// the permissions counted as one.
    pub(crate) fn progress(self, permission_pages: PermissionPages) -> usize {
        let permissions_place = usize::from(permission_pages != PermissionPages::Absent);
        match self {
            SetupPage::AiProvider => 1,
            SetupPage::PortalPermissions
            | SetupPage::Microphone
            | SetupPage::ScreenRecording
            | SetupPage::ScreenRecordingGranted => 2,
            SetupPage::Preferences => 2 + permissions_place,
            SetupPage::FirstTry => 3 + permissions_place,
        }
    }

    /// How many places the header's progress has.
    pub(crate) fn progress_count(permission_pages: PermissionPages) -> usize {
        3 + usize::from(permission_pages != PermissionPages::Absent)
    }

    /// The page that "Avanti" leads to: past the permissions where there
    /// are none, and past the screens that grant screen recording when it is
    /// granted. `None` after the last.
    pub(crate) fn next(self, permission_pages: PermissionPages) -> Option<SetupPage> {
        match (self, permission_pages) {
            (SetupPage::AiProvider, PermissionPages::Absent) => Some(SetupPage::Preferences),
            (SetupPage::AiProvider, PermissionPages::System { .. } | PermissionPages::Microphone) => {
                Some(SetupPage::Microphone)
            }
            (SetupPage::AiProvider, PermissionPages::Portal) => Some(SetupPage::PortalPermissions),
            (SetupPage::Microphone, PermissionPages::System { screen_recording: true }) => {
                Some(SetupPage::ScreenRecordingGranted)
            }
            (SetupPage::Microphone, PermissionPages::Microphone) => Some(SetupPage::Preferences),
            (
                SetupPage::Microphone,
                PermissionPages::System { screen_recording: false } | PermissionPages::Absent | PermissionPages::Portal,
            ) => Some(SetupPage::ScreenRecording),
            // Only the restart leaves the screens that grant screen recording.
            (SetupPage::ScreenRecording, _) => None,
            (SetupPage::PortalPermissions | SetupPage::ScreenRecordingGranted, _) => Some(SetupPage::Preferences),
            (SetupPage::Preferences, _) => Some(SetupPage::FirstTry),
            (SetupPage::FirstTry, _) => None,
        }
    }

    /// The page on which the wizard opens when asked for this one: the
    /// permissions' pages of the system, and back on the page that grants
    /// screen recording when a restart came before it was granted.
    pub(crate) fn opening(self, permission_pages: PermissionPages) -> SetupPage {
        match (self, permission_pages) {
            (
                SetupPage::PortalPermissions
                | SetupPage::Microphone
                | SetupPage::ScreenRecording
                | SetupPage::ScreenRecordingGranted,
                PermissionPages::Absent,
            ) => SetupPage::Preferences,
            (
                SetupPage::Microphone | SetupPage::ScreenRecording | SetupPage::ScreenRecordingGranted,
                PermissionPages::Portal,
            ) => SetupPage::PortalPermissions,
            (SetupPage::PortalPermissions, PermissionPages::System { .. } | PermissionPages::Microphone) => {
                SetupPage::Microphone
            }
            (SetupPage::ScreenRecording | SetupPage::ScreenRecordingGranted, PermissionPages::Microphone) => {
                SetupPage::Preferences
            }
            (
                SetupPage::ScreenRecordingGranted | SetupPage::Preferences | SetupPage::FirstTry,
                PermissionPages::System { screen_recording: false },
            ) => SetupPage::ScreenRecording,
            (SetupPage::AiProvider | SetupPage::Preferences | SetupPage::FirstTry, _)
            | (SetupPage::PortalPermissions, PermissionPages::Portal)
            | (SetupPage::Microphone | SetupPage::ScreenRecording, PermissionPages::System { .. })
            | (SetupPage::Microphone, PermissionPages::Microphone)
            | (SetupPage::ScreenRecordingGranted, PermissionPages::System { screen_recording: true }) => self,
        }
    }

    /// The page that "Indietro" leads to, `None` on the first.
    pub(crate) fn back(self, permission_pages: PermissionPages) -> Option<SetupPage> {
        match (self, permission_pages) {
            (SetupPage::AiProvider, _) => None,
            (SetupPage::PortalPermissions | SetupPage::Microphone, _) => Some(SetupPage::AiProvider),
            (SetupPage::ScreenRecording | SetupPage::ScreenRecordingGranted, _) => Some(SetupPage::Microphone),
            (SetupPage::Preferences, PermissionPages::Absent) => Some(SetupPage::AiProvider),
            (SetupPage::Preferences, PermissionPages::Portal) => Some(SetupPage::PortalPermissions),
            (SetupPage::Preferences, PermissionPages::Microphone) => Some(SetupPage::Microphone),
            (SetupPage::Preferences, PermissionPages::System { screen_recording: true }) => {
                Some(SetupPage::ScreenRecordingGranted)
            }
            (SetupPage::Preferences, PermissionPages::System { screen_recording: false }) => {
                Some(SetupPage::ScreenRecording)
            }
            (SetupPage::FirstTry, _) => Some(SetupPage::Preferences),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_permissions_the_ai_provider_leads_to_the_preferences() {
        // Exercise
        let next_page = SetupPage::AiProvider.next(PermissionPages::Absent);

        // Verify
        assert_eq!(next_page, Some(SetupPage::Preferences));
    }

    #[test]
    fn with_screen_recording_granted_the_microphone_leads_to_it_shown_as_granted() {
        // Exercise
        let next_page = SetupPage::Microphone.next(PermissionPages::System { screen_recording: true });

        // Verify
        assert_eq!(next_page, Some(SetupPage::ScreenRecordingGranted));
    }

    #[test]
    fn without_screen_recording_the_pages_that_grant_it_lead_nowhere_but_by_the_restart() {
        // Exercise
        let next_page = SetupPage::ScreenRecording.next(PermissionPages::System { screen_recording: false });

        // Verify
        assert_eq!(next_page, None);
    }

    #[test]
    fn going_back_from_the_preferences_after_the_restart_shows_screen_recording_granted() {
        // Exercise
        let previous_page = SetupPage::Preferences.back(PermissionPages::System { screen_recording: true });

        // Verify
        assert_eq!(previous_page, Some(SetupPage::ScreenRecordingGranted));
    }

    #[test]
    fn without_permissions_the_try_is_the_third_of_three() {
        // Exercise
        let progress =
            (SetupPage::FirstTry.progress(PermissionPages::Absent), SetupPage::progress_count(PermissionPages::Absent));

        // Verify
        assert_eq!(progress, (3, 3));
    }

    #[test]
    fn a_restart_without_screen_recording_granted_opens_on_the_page_that_grants_it() {
        // Exercise
        let opening_page = SetupPage::Preferences.opening(PermissionPages::System { screen_recording: false });

        // Verify
        assert_eq!(opening_page, SetupPage::ScreenRecording);
    }

    #[test]
    fn a_restart_with_screen_recording_granted_opens_on_the_preferences() {
        // Exercise
        let opening_page = SetupPage::Preferences.opening(PermissionPages::System { screen_recording: true });

        // Verify
        assert_eq!(opening_page, SetupPage::Preferences);
    }

    #[test]
    fn without_permissions_a_permission_page_opens_on_the_preferences() {
        // Exercise
        let opening_page = SetupPage::Microphone.opening(PermissionPages::Absent);

        // Verify
        assert_eq!(opening_page, SetupPage::Preferences);
    }

    #[test]
    fn under_wayland_the_ai_provider_leads_to_the_desktops_dialogs() {
        // Exercise
        let next_page = SetupPage::AiProvider.next(PermissionPages::Portal);

        // Verify
        assert_eq!(next_page, Some(SetupPage::PortalPermissions));
    }

    #[test]
    fn under_wayland_the_desktops_dialogs_are_the_second_of_four() {
        // Exercise
        let progress = (
            SetupPage::PortalPermissions.progress(PermissionPages::Portal),
            SetupPage::progress_count(PermissionPages::Portal),
        );

        // Verify
        assert_eq!(progress, (2, 4));
    }

    #[test]
    fn under_wayland_going_back_from_the_preferences_shows_the_desktops_dialogs() {
        // Exercise
        let previous_page = SetupPage::Preferences.back(PermissionPages::Portal);

        // Verify
        assert_eq!(previous_page, Some(SetupPage::PortalPermissions));
    }

    #[test]
    fn with_the_microphone_alone_the_microphone_leads_to_the_preferences() {
        // Exercise
        let next_page = SetupPage::Microphone.next(PermissionPages::Microphone);

        // Verify
        assert_eq!(next_page, Some(SetupPage::Preferences));
    }

    #[test]
    fn with_the_microphone_alone_going_back_from_the_preferences_shows_the_microphone() {
        // Exercise
        let previous_page = SetupPage::Preferences.back(PermissionPages::Microphone);

        // Verify
        assert_eq!(previous_page, Some(SetupPage::Microphone));
    }

    #[test]
    fn with_the_microphone_alone_a_screen_recording_page_opens_on_the_preferences() {
        // Exercise
        let opening_page = SetupPage::ScreenRecording.opening(PermissionPages::Microphone);

        // Verify
        assert_eq!(opening_page, SetupPage::Preferences);
    }
}
