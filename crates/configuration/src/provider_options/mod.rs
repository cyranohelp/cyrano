//! The provider options: how the desktop app uses an AI provider that it
//! reaches with the user's provider key, each AI provider's apart. With
//! Cyrano as the AI provider the server chooses them, except the voice: the
//! desktop app reads aloud in Cyrano's own.

pub(crate) mod gemini_options;
pub(crate) mod gemini_voice;
pub(crate) mod openai_options;
pub(crate) mod openai_voice;
pub(crate) mod reasoning_level;
