use serde::{Deserialize, Serialize};

/// A voice of OpenAI's Realtime API, with which the speech synthesizer reads
/// aloud: written in the file by OpenAI's own name of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum OpenAiVoice {
    Alloy,
    Ash,
    Ballad,
    Cedar,
    Coral,
    /// A male voice, as Cyrano is a male character. The site's demos speak
    /// with it too: `packages/site/scripts/demoVoices/speakAsCyrano.ts`.
    #[default]
    Echo,
    Marin,
    Sage,
    Shimmer,
    Verse,
}

impl OpenAiVoice {
    /// In the settings window's order: the default first, then by name.
    pub const ALL: [OpenAiVoice; 10] = [
        OpenAiVoice::Echo,
        OpenAiVoice::Alloy,
        OpenAiVoice::Ash,
        OpenAiVoice::Ballad,
        OpenAiVoice::Cedar,
        OpenAiVoice::Coral,
        OpenAiVoice::Marin,
        OpenAiVoice::Sage,
        OpenAiVoice::Shimmer,
        OpenAiVoice::Verse,
    ];

    /// OpenAI's name of the voice, which its API takes.
    pub fn name(self) -> &'static str {
        match self {
            OpenAiVoice::Alloy => "alloy",
            OpenAiVoice::Ash => "ash",
            OpenAiVoice::Ballad => "ballad",
            OpenAiVoice::Cedar => "cedar",
            OpenAiVoice::Coral => "coral",
            OpenAiVoice::Echo => "echo",
            OpenAiVoice::Marin => "marin",
            OpenAiVoice::Sage => "sage",
            OpenAiVoice::Shimmer => "shimmer",
            OpenAiVoice::Verse => "verse",
        }
    }
}

impl From<OpenAiVoice> for String {
    fn from(openai_voice: OpenAiVoice) -> String {
        openai_voice.name().to_string()
    }
}

impl TryFrom<String> for OpenAiVoice {
    type Error = String;

    fn try_from(name: String) -> Result<OpenAiVoice, String> {
        OpenAiVoice::ALL.into_iter().find(|openai_voice| openai_voice.name() == name).ok_or_else(|| {
            let names: Vec<&str> = OpenAiVoice::ALL.into_iter().map(OpenAiVoice::name).collect();
            format!("openai_voice is \"{name}\": it must be one of {}", names.join(", "))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_is_read_by_openais_name() {
        // Exercise and verify
        assert_eq!(OpenAiVoice::try_from("marin".to_string()), Ok(OpenAiVoice::Marin));
    }

    #[test]
    fn a_name_that_is_not_an_openai_voice_is_refused() {
        // Exercise and verify
        assert!(OpenAiVoice::try_from("Puck".to_string()).is_err());
    }
}
