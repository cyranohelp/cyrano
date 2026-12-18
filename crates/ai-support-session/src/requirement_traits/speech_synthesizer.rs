use crate::Language;

/// Speaks text aloud, in the language of each text.
pub trait SpeechSynthesizer: Send {
    /// Starts speaking `text`, which is in `language`, after stopping
    /// anything still being spoken. It returns at once.
    fn speak(&self, text: &str, language: Language);

    fn stop(&self);

    /// Whether it is still speaking the last text: it has neither finished
    /// nor been stopped.
    fn is_speaking(&self) -> bool;
}
