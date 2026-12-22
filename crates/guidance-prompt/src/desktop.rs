/// The desktop that the instructions describe to the guidance model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desktop {
    Macos,
    /// Ubuntu with the XFCE desktop.
    Linux,
    /// Windows 11.
    Windows,
}
