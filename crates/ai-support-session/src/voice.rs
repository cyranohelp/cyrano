/// Whether the desktop app reads aloud, and whether it is speaking now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// The configuration turns the voice off: nothing is said, and there is
    /// nothing to repeat.
    Off,
    Silent,
    Speaking,
}
