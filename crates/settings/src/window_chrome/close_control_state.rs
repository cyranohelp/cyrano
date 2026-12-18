/// How the close control shows the pointer and the window's focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CloseControlState {
    Rest,
    Hovered,
    Pressed,
    /// The window is not the one the user works in.
    Inactive,
}

impl CloseControlState {
    /// Pressed, then under the pointer, wins over an inactive window, as
    /// the system's own controls light up under the pointer of a window in
    /// the background.
    pub(crate) fn of(pressed: bool, hovered: bool, window_focused: bool) -> Self {
        if pressed {
            CloseControlState::Pressed
        } else if hovered {
            CloseControlState::Hovered
        } else if window_focused {
            CloseControlState::Rest
        } else {
            CloseControlState::Inactive
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CloseControlState;

    #[test]
    fn a_control_under_the_pointer_of_an_inactive_window_shows_as_hovered() {
        // Exercise
        let close_control_state = CloseControlState::of(false, true, false);

        // Verify
        assert_eq!(close_control_state, CloseControlState::Hovered);
    }

    #[test]
    fn a_control_away_from_the_pointer_of_an_inactive_window_shows_as_inactive() {
        // Exercise
        let close_control_state = CloseControlState::of(false, false, false);

        // Verify
        assert_eq!(close_control_state, CloseControlState::Inactive);
    }

    #[test]
    fn a_pressed_control_shows_as_pressed_though_under_the_pointer() {
        // Exercise
        let close_control_state = CloseControlState::of(true, true, true);

        // Verify
        assert_eq!(close_control_state, CloseControlState::Pressed);
    }
}
