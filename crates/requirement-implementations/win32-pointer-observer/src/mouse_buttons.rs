/// The physical buttons of a mouse, in the order of their press counts:
/// the left, right and middle buttons, and the two on the side.
pub(crate) const BUTTON_COUNT: usize = 5;

/// `VK_LBUTTON`, `VK_RBUTTON`, `VK_MBUTTON`, `VK_XBUTTON1` and `VK_XBUTTON2`,
/// the virtual keys of the physical buttons, in their order.
pub(crate) const VIRTUAL_KEYS: [u16; BUTTON_COUNT] = [0x01, 0x02, 0x04, 0x05, 0x06];

const LEFT_BUTTON: usize = 0;
const RIGHT_BUTTON: usize = 1;
const MIDDLE_BUTTON: usize = 2;
const FIRST_SIDE_BUTTON: usize = 3;
const SECOND_SIDE_BUTTON: usize = 4;

/// The mouse's buttons as the user sees them, each the index of a physical
/// button: Windows's state and raw input of a button are those of the
/// physical button, whatever the user swapped in the mouse's settings, as a
/// left-handed user does to make the right button the primary one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MouseButtons {
    /// The physical button that is the primary one.
    pub(crate) primary: usize,
    /// The other physical buttons: the secondary one, the middle one, and the
    /// back and forward buttons on the side.
    pub(crate) others: [usize; BUTTON_COUNT - 1],
}

impl MouseButtons {
    /// The buttons, with the left and right ones `swapped` or not.
    pub(crate) fn of(swapped: bool) -> MouseButtons {
        let (primary, secondary) = if swapped { (RIGHT_BUTTON, LEFT_BUTTON) } else { (LEFT_BUTTON, RIGHT_BUTTON) };
        MouseButtons { primary, others: [secondary, MIDDLE_BUTTON, FIRST_SIDE_BUTTON, SECOND_SIDE_BUTTON] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_left_button_is_the_primary_one_by_default() {
        // Exercise
        let mouse_buttons = MouseButtons::of(false);

        // Verify
        assert_eq!(mouse_buttons.primary, LEFT_BUTTON);
    }

    #[test]
    fn the_right_button_is_the_primary_one_once_swapped() {
        // Exercise
        let mouse_buttons = MouseButtons::of(true);

        // Verify
        assert_eq!(mouse_buttons.primary, RIGHT_BUTTON);
    }

    #[test]
    fn the_left_button_is_another_button_once_swapped() {
        // Exercise
        let mouse_buttons = MouseButtons::of(true);

        // Verify
        assert!(mouse_buttons.others.contains(&LEFT_BUTTON));
    }

    #[test]
    fn the_middle_button_is_another_button() {
        // Exercise
        let mouse_buttons = MouseButtons::of(false);

        // Verify
        assert!(mouse_buttons.others.contains(&MIDDLE_BUTTON));
    }
}
