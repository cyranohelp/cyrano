use crate::{
    Clock, GuidanceModel, HelperCallReceiver, KeyObserver, Microphone, PointerObserver, ScreenCapturer,
    SoundEffectPlayer, SpeechRecognizer, SpeechSynthesizer, UpdateInstaller,
};

/// The AI support session's requirements. Every one is required, except where `None` has
/// a meaning of its own.
pub struct Requirements {
    pub guidance_model: Box<dyn GuidanceModel>,
    pub microphone: Box<dyn Microphone>,
    pub speech_recognizer: Box<dyn SpeechRecognizer>,
    /// `None` when the voice is off: the AI support session then says nothing, and offers
    /// nothing to repeat.
    pub speech_synthesizer: Option<Box<dyn SpeechSynthesizer>>,
    pub sound_effect_player: Box<dyn SoundEffectPlayer>,
    pub screen_capturer: Box<dyn ScreenCapturer>,
    /// `None` where the desktop app has no way to read the pointer over
    /// another application's window: a click step then ends when the user
    /// presses the next button, as a manual step does.
    pub pointer_observer: Option<Box<dyn PointerObserver>>,
    /// `None` where the desktop app has no way to see the keys pressed in
    /// other applications: an answer is then never taken for out of date.
    pub key_observer: Option<Box<dyn KeyObserver>>,
    pub clock: Box<dyn Clock>,
    pub helper_call_receiver: Box<dyn HelperCallReceiver>,
    /// `None` where no update ever waits for the user's yes: on Linux, where
    /// apt installs them, and in the demo.
    pub update_installer: Option<Box<dyn UpdateInstaller>>,
}
