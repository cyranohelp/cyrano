use serde::{Deserialize, Serialize};

/// The language the user speaks, and in which the server writes and speaks
/// for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Italian: `"it"`.
    It,
    /// English: `"en"`.
    En,
    /// Lithuanian: `"lt"`.
    Lt,
    /// Spanish: `"es"`.
    Es,
    /// French: `"fr"`.
    Fr,
    /// German: `"de"`.
    De,
    /// Portuguese: `"pt"`.
    Pt,
    /// Polish: `"pl"`.
    Pl,
}
