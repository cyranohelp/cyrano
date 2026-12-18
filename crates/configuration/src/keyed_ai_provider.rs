/// An AI provider that the desktop app reaches directly, with the user's own
/// provider key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyedAiProvider {
    OpenAi,
    Gemini,
}
