use serde::{Deserialize, Serialize};

/// The operating system of the user's computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    /// `"macos"`.
    Macos,
    /// `"linux"`: Ubuntu with the XFCE desktop.
    Linux,
    /// `"windows"`: Windows 11.
    Windows,
}
