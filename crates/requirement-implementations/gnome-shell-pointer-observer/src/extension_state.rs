/// Where GNOME Shell is with one extension: its `ExtensionState`, which
/// `org.gnome.Shell.Extensions` gives as a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExtensionState {
    Active,
    Inactive,
    Error,
    OutOfDate,
    Downloading,
    /// Loaded, and never enabled since the login.
    Initialized,
    Deactivating,
    Activating,
    /// Not installed, or installed since GNOME Shell started: GNOME Shell
    /// looks for extensions only when it starts, at the login.
    Uninstalled,
}

impl ExtensionState {
    /// The state that GNOME Shell numbers `number`, or `None` for a number
    /// that a later GNOME may add.
    pub(crate) fn from_number(number: f64) -> Option<ExtensionState> {
        // GNOME Shell's JavaScript numbers are doubles: whole ones compare
        // exactly.
        let state = match number {
            1.0 => ExtensionState::Active,
            2.0 => ExtensionState::Inactive,
            3.0 => ExtensionState::Error,
            4.0 => ExtensionState::OutOfDate,
            5.0 => ExtensionState::Downloading,
            6.0 => ExtensionState::Initialized,
            7.0 => ExtensionState::Deactivating,
            8.0 => ExtensionState::Activating,
            99.0 => ExtensionState::Uninstalled,
            _ => return None,
        };
        Some(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_one_is_the_active_state() {
        // Exercise and verify
        assert_eq!(ExtensionState::from_number(1.0), Some(ExtensionState::Active));
    }

    #[test]
    fn the_number_six_is_the_initialized_state() {
        // Exercise and verify
        assert_eq!(ExtensionState::from_number(6.0), Some(ExtensionState::Initialized));
    }

    #[test]
    fn a_number_that_gnome_shell_does_not_define_is_no_state() {
        // Exercise and verify
        assert_eq!(ExtensionState::from_number(9.0), None);
    }
}
