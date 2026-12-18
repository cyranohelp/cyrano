use serde::{Deserialize, Serialize};

/// A voice of Gemini's Live API, with which the speech synthesizer reads
/// aloud: written in the file by Gemini's own name of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum GeminiVoice {
    Aoede,
    Charon,
    Fenrir,
    Kore,
    Leda,
    Orus,
    /// A male voice, as Cyrano is a male character.
    #[default]
    Puck,
    Zephyr,
}

impl GeminiVoice {
    /// In the settings window's order: the default first, then by name.
    pub const ALL: [GeminiVoice; 8] = [
        GeminiVoice::Puck,
        GeminiVoice::Aoede,
        GeminiVoice::Charon,
        GeminiVoice::Fenrir,
        GeminiVoice::Kore,
        GeminiVoice::Leda,
        GeminiVoice::Orus,
        GeminiVoice::Zephyr,
    ];

    /// Gemini's name of the voice, which its API takes.
    pub fn name(self) -> &'static str {
        match self {
            GeminiVoice::Aoede => "Aoede",
            GeminiVoice::Charon => "Charon",
            GeminiVoice::Fenrir => "Fenrir",
            GeminiVoice::Kore => "Kore",
            GeminiVoice::Leda => "Leda",
            GeminiVoice::Orus => "Orus",
            GeminiVoice::Puck => "Puck",
            GeminiVoice::Zephyr => "Zephyr",
        }
    }
}

impl From<GeminiVoice> for String {
    fn from(gemini_voice: GeminiVoice) -> String {
        gemini_voice.name().to_string()
    }
}

impl TryFrom<String> for GeminiVoice {
    type Error = String;

    fn try_from(name: String) -> Result<GeminiVoice, String> {
        GeminiVoice::ALL.into_iter().find(|gemini_voice| gemini_voice.name() == name).ok_or_else(|| {
            let names: Vec<&str> = GeminiVoice::ALL.into_iter().map(GeminiVoice::name).collect();
            format!("gemini_voice is \"{name}\": it must be one of {}", names.join(", "))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_is_read_by_geminis_name() {
        // Exercise and verify
        assert_eq!(GeminiVoice::try_from("Kore".to_string()), Ok(GeminiVoice::Kore));
    }

    #[test]
    fn a_name_that_is_not_a_gemini_voice_is_refused() {
        // Exercise and verify
        assert!(GeminiVoice::try_from("echo".to_string()).is_err());
    }
}
