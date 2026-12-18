use crate::{CautionLevel, PixelRect, SuggestedAction};

/// Guidance that answers a question about the screen, with nothing for the
/// user to do: where something is, such as «Dov'è il pulsante per
/// salvare?», or what an area of the screen shows, such as «Cosa vuol dire
/// questo messaggio?».
///
/// The guidance model's implementation guarantees that the text is not empty,
/// that the target lies inside the screenshot it was given for, and that it
/// has at most two suggested actions.
#[derive(Clone, Debug, PartialEq)]
pub struct Indication {
    /// The short sentence that answers him, like «È questo qui» or «Non
    /// trova la stampante».
    pub text: String,
    /// The reason, or what the area means for him: also why it deserves
    /// care, when it has a caution level.
    pub detail: Option<String>,
    /// One element, or the area that the answer is about: a message, a
    /// dialog, a box of a bill, a paragraph.
    pub target: PixelRect,
    /// How much care what it answers about deserves, as a caution's level.
    /// Its detail says why: an indication shows no reason of its own.
    pub caution_level: Option<CautionLevel>,
    /// What the user could do next, the main one first, when the answer
    /// leaves the path he asked for: at most two, often none.
    pub suggested_actions: Vec<SuggestedAction>,
}
