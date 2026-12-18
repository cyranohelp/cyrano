use wasm_bindgen::prelude::wasm_bindgen;

/// Who seals a room message, or who opens it: in TypeScript,
/// `"desktopApp" | "supportApp"`. The support app seals and opens as
/// `supportApp`; its tests play the desktop app as `desktopApp`.
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    DesktopApp = "desktopApp",
    SupportApp = "supportApp",
}

impl Role {
    /// wasm-bindgen's string enums also have a variant for any other string,
    /// which TypeScript's type excludes.
    pub(crate) fn to_protocol(self) -> Option<cyrano_support_protocol::Role> {
        match self {
            Self::DesktopApp => Some(cyrano_support_protocol::Role::DesktopApp),
            Self::SupportApp => Some(cyrano_support_protocol::Role::SupportApp),
            Self::__Invalid => None,
        }
    }
}
