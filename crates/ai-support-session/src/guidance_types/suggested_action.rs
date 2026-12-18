use crate::{ClickStep, Request};

/// What an indication suggests that the user do next, when its answer leaves
/// the path he asked for: a likely scam, an error, or a question that leaves
/// nothing to do. Never towards a scam or a danger. If he accepts it, its
/// request becomes the AI support session's, in the same conversation, and
/// the model guides him through it as its own suggestion, never as his
/// words.
///
/// The guidance model's implementation guarantees that the label is one line
/// and not empty.
#[derive(Clone, Debug, PartialEq)]
pub struct SuggestedAction {
    /// The button's text, a few words in the guidance's language that name
    /// what it does, like «Mostrami come eliminarla».
    pub label: String,
    /// The request that the guidance model would guide the user through,
    /// as he would ask it, like «Voglio eliminare questa email».
    pub request: Request,
    /// The first step of `request`, when it is a click on the screen of the
    /// indication, like the message's Delete button: accepting the action
    /// then shows it at once, without looking at the screen again. The step
    /// comes from the same answer, about the same screen, which the
    /// indication's end at any click keeps as it was; where the user's
    /// clicks cannot be seen, or after a key pressed, the desktop app looks
    /// again instead.
    pub first_step: Option<ClickStep>,
}
