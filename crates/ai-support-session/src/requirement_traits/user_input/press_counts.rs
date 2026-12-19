/// How many times the system has seen each kind of button pressed, counted
/// from some moment before the first snapshot. Each count grows by one at
/// each press, and wraps around at its maximum. Two snapshots' counts tell
/// whether a press came between them, even when the press and its release
/// both did, which neither snapshot's buttons show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressCounts {
    /// The presses of the primary button.
    pub primary: u32,
    /// The presses of every other button.
    pub other: u32,
}
