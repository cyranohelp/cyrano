use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    AiProvider, ConfigurationDirectory, DevelopmentServerUrls, GeminiVoice, Language, LanguagePreference, MemoryPeriod,
    OpenAiVoice, ReasoningLevel, RelayUrl, Shortcut, ShortcutMode, UpdateInstallation,
};

/// `config.toml` as written. Every value is optional, and a missing one takes
/// its default; values of a closed set are parsed into their type here.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigurationFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<LanguagePreference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_instructions_path: Option<String>,
    /// Whether the desktop app reads its steps and messages aloud: on unless set
    /// to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_aloud: Option<bool>,
    /// Whether the desktop app plays its sound effects, the knocks before it
    /// listens and the bells as a remote support session connects and ends:
    /// on unless set to false. The ringtone of a helper call plays either
    /// way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_effects: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<Shortcut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shortcut_mode: Option<ShortcutMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_provider: Option<AiProvider>,
    /// The provider options of OpenAI, reached with the user's own provider
    /// key: see [`OpenAiOptions`](crate::OpenAiOptions), which gives their
    /// defaults. With Cyrano as the AI provider, the server chooses its own,
    /// except the voice: the desktop app reads aloud in Cyrano's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_guidance_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_reasoning_level: Option<ReasoningLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_fast_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_transcription_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_speech_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_voice: Option<OpenAiVoice>,
    /// The provider options of Gemini, reached with the user's own provider
    /// key: see [`GeminiOptions`](crate::GeminiOptions).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_guidance_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_reasoning_level: Option<ReasoningLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_priority_inference: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_transcription_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_speech_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gemini_voice: Option<GeminiVoice>,
    /// For how long the memory keeps each AI support session's memory
    /// record, in days: 0, 1, 7 or 30, and 0 keeps nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_days: Option<MemoryPeriod>,
    /// Whether each memory record also keeps its conversation, screenshots
    /// included, for diagnosis: off unless set to true. Turned off, the
    /// memory forgets the conversations it kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_keeps_conversations: Option<bool>,
    /// The relay server through which the desktop app pairs with its
    /// helpers and holds remote support sessions: Cyrano's, unless set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relay_url: Option<RelayUrl>,
    /// On macOS, whether a newer release installs by itself or once the user
    /// says yes: by itself, unless set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_installation: Option<UpdateInstallation>,
}

impl ConfigurationFile {
    /// Parses `text`, which may choose Cyrano as the AI provider only while
    /// `api_base_url`, the API's base URL of [`DevelopmentServerUrls`], is set
    /// and not blank.
    fn parse(text: &str, api_base_url: Option<&str>) -> Result<ConfigurationFile, String> {
        let configuration_file: ConfigurationFile = toml::from_str(text).map_err(|error| error.to_string())?;
        // Cyrano, as the AI provider, returns when its service opens. Until
        // then only a desktop app that points at another server of Cyrano, as
        // the install tests point it at the fake server, may choose it: in a
        // build with the feature `development-server-urls`, while
        // `CYRANO_API_BASE_URL` is set. A build without it, as every release
        // is, never may, whatever the environment holds.
        let accepts_cyrano = api_base_url.is_some_and(|api_base_url| !api_base_url.trim().is_empty());
        if configuration_file.ai_provider == Some(AiProvider::Cyrano) && !accepts_cyrano {
            return Err("ai_provider = \"cyrano\" is not offered yet: choose \"openai\" or \"gemini\"".to_string());
        }
        Ok(configuration_file)
    }

    /// Reads the file at `path`. A missing file is an empty configuration.
    /// It may choose Cyrano as the AI provider only in a build with the
    /// feature `development-server-urls`, while
    /// [`DevelopmentServerUrls::API_BASE_URL_VARIABLE`] is set.
    pub fn load(path: &Path) -> Result<ConfigurationFile, String> {
        let development_server_urls = DevelopmentServerUrls::read();
        match std::fs::read_to_string(path) {
            Ok(text) => ConfigurationFile::parse(&text, development_server_urls.api_base_url.as_deref())
                .map_err(|error| format!("{}: {error}", path.display())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(ConfigurationFile::default()),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }

    fn to_text(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|error| error.to_string())
    }

    /// Writes the file at `path`, and creates its directory.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = self.to_text()?;
        let describe = |error: std::io::Error| format!("{}: {error}", path.display());
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory).map_err(describe)?;
        }
        std::fs::write(path, text).map_err(describe)
    }

    /// The language it chooses on this computer, whose locale decides when
    /// the file chooses none.
    pub fn language(&self) -> Language {
        self.language.unwrap_or_default().language(sys_locale::get_locale().as_deref())
    }

    /// Where the additional instructions are: the configured path, with `~/` expanded,
    /// or the configuration directory's file of them.
    pub fn additional_instructions_path(&self, home: &Path) -> PathBuf {
        match self.additional_instructions_path.clone().and_then(non_empty) {
            Some(path) => match path.strip_prefix("~/") {
                Some(relative_path) => home.join(relative_path),
                None => PathBuf::from(path),
            },
            None => ConfigurationDirectory::of_home(home).additional_instructions_file(),
        }
    }
}

/// Blank text counts as missing; other text is trimmed.
pub(crate) fn non_empty(text: String) -> Option<String> {
    let trimmed_text = text.trim();
    (!trimmed_text.is_empty()).then(|| trimmed_text.to_string())
}

#[cfg(test)]
mod tests {
    use keyboard_types::{Code, Modifiers};

    use super::*;

    #[test]
    fn a_complete_file_saved_and_loaded_back_is_identical() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("cyrano").join("config.toml");

        // Exercise
        let configuration_file = ConfigurationFile {
            language: Some(LanguagePreference::Lithuanian),
            additional_instructions_path: Some("~/note.md".to_string()),
            read_aloud: Some(false),
            sound_effects: Some(false),
            shortcut: Some(Shortcut { modifiers: Modifiers::CONTROL | Modifiers::ALT, code: Code::KeyH }),
            shortcut_mode: Some(ShortcutMode::PressTwice),
            ai_provider: Some(AiProvider::Gemini),
            openai_guidance_model: Some("gpt-6.2-sol".to_string()),
            openai_reasoning_level: Some(ReasoningLevel::High),
            openai_fast_mode: Some(true),
            openai_transcription_model: Some("gpt-live-transcribe-2".to_string()),
            openai_speech_model: Some("gpt-realtime-3".to_string()),
            openai_voice: Some(OpenAiVoice::Marin),
            gemini_guidance_model: Some("gemini-4-helium".to_string()),
            gemini_reasoning_level: Some(ReasoningLevel::Minimal),
            gemini_priority_inference: Some(true),
            gemini_transcription_model: Some("gemini-transcribe-live-2".to_string()),
            gemini_speech_model: Some("gemini-4-live".to_string()),
            gemini_voice: Some(GeminiVoice::Kore),
            memory_days: Some(MemoryPeriod::Never),
            memory_keeps_conversations: Some(true),
            relay_url: Some(RelayUrl::try_from("ws://localhost:8787".to_string()).unwrap()),
            update_installation: Some(UpdateInstallation::Ask),
        };
        configuration_file.save(&path).unwrap();
        let loaded_configuration_file = ConfigurationFile::load(&path);

        // Verify
        assert_eq!(loaded_configuration_file, Ok(configuration_file));
    }

    #[test]
    fn an_empty_file_saved_and_loaded_back_is_identical() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("config.toml");

        // Exercise
        ConfigurationFile::default().save(&path).unwrap();
        let loaded_configuration_file = ConfigurationFile::load(&path);

        // Verify
        assert_eq!(loaded_configuration_file, Ok(ConfigurationFile::default()));
    }

    #[test]
    fn a_missing_file_loads_as_an_empty_configuration() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();

        // Exercise
        let configuration_file = ConfigurationFile::load(&temporary_directory.path().join("config.toml"));

        // Verify
        assert_eq!(configuration_file, Ok(ConfigurationFile::default()));
    }

    #[test]
    fn the_example_configuration_parses() {
        // Exercise
        let configuration_file = ConfigurationFile::parse(include_str!("../../../config.example.toml"), None);

        // Verify
        assert!(configuration_file.is_ok(), "{configuration_file:?}");
    }

    #[test]
    fn a_memory_period_of_thirty_days_is_read() {
        // Exercise
        let configuration_file = ConfigurationFile::parse("memory_days = 30\n", None);

        // Verify
        assert_eq!(
            configuration_file.map(|configuration_file| configuration_file.memory_days),
            Ok(Some(MemoryPeriod::ThirtyDays))
        );
    }

    #[test]
    fn a_memory_period_that_is_not_a_choice_is_an_error() {
        // Exercise and verify
        assert!(ConfigurationFile::parse("memory_days = 90\n", None).is_err());
    }

    #[test]
    fn keeping_the_memorys_conversations_is_read() {
        // Exercise
        let configuration_file = ConfigurationFile::parse("memory_keeps_conversations = true\n", None);

        // Verify
        assert_eq!(
            configuration_file.map(|configuration_file| configuration_file.memory_keeps_conversations),
            Ok(Some(true))
        );
    }

    #[test]
    fn keeping_the_memorys_conversations_other_than_true_or_false_is_an_error() {
        // Exercise and verify
        assert!(ConfigurationFile::parse("memory_keeps_conversations = \"yes\"\n", None).is_err());
    }

    #[test]
    fn an_unknown_field_is_an_error() {
        // Exercise and verify
        assert!(ConfigurationFile::parse("guidance_provider = \"gemini\"\n", None).is_err());
    }

    #[test]
    fn cyrano_as_the_ai_provider_is_refused_as_not_offered_yet_without_the_apis_url() {
        // Exercise
        let configuration_file = ConfigurationFile::parse("ai_provider = \"cyrano\"\n", None);

        // Verify
        assert_eq!(
            configuration_file,
            Err("ai_provider = \"cyrano\" is not offered yet: choose \"openai\" or \"gemini\"".to_string())
        );
    }

    #[test]
    fn cyrano_as_the_ai_provider_is_an_error_with_a_blank_apis_url() {
        // Exercise and verify
        assert!(ConfigurationFile::parse("ai_provider = \"cyrano\"\n", Some(" ")).is_err());
    }

    #[test]
    fn cyrano_as_the_ai_provider_is_read_with_the_apis_url_set() {
        // Exercise
        let configuration_file = ConfigurationFile::parse("ai_provider = \"cyrano\"\n", Some("http://127.0.0.1:8080"));

        // Verify
        assert_eq!(
            configuration_file.map(|configuration_file| configuration_file.ai_provider),
            Ok(Some(AiProvider::Cyrano))
        );
    }

    #[test]
    fn a_reasoning_level_is_read() {
        // Exercise
        let configuration_file = ConfigurationFile::parse("gemini_reasoning_level = \"medium\"\n", None);

        // Verify
        assert_eq!(
            configuration_file.map(|configuration_file| configuration_file.gemini_reasoning_level),
            Ok(Some(ReasoningLevel::Medium))
        );
    }

    #[test]
    fn a_reasoning_level_that_is_not_a_choice_is_an_error() {
        // Exercise and verify
        assert!(ConfigurationFile::parse("openai_reasoning_level = \"xhigh\"\n", None).is_err());
    }

    #[test]
    fn an_openai_voice_is_read_by_openais_name() {
        // Exercise
        let configuration_file = ConfigurationFile::parse("openai_voice = \"cedar\"\n", None);

        // Verify
        assert_eq!(
            configuration_file.map(|configuration_file| configuration_file.openai_voice),
            Ok(Some(OpenAiVoice::Cedar))
        );
    }

    #[test]
    fn a_gemini_voice_as_the_openai_voice_is_an_error() {
        // Exercise and verify
        assert!(ConfigurationFile::parse("openai_voice = \"Puck\"\n", None).is_err());
    }

    #[test]
    fn a_additional_instructions_path_under_home_is_expanded() {
        // Exercise
        let configuration_file =
            ConfigurationFile::parse("additional_instructions_path = \"~/note.md\"\n", None).unwrap();
        let additional_instructions_path = configuration_file.additional_instructions_path(Path::new("/home/mario"));

        // Verify
        assert_eq!(additional_instructions_path, PathBuf::from("/home/mario/note.md"));
    }

    #[test]
    fn without_a_additional_instructions_path_the_notes_are_in_the_configuration_directory() {
        // Exercise
        let additional_instructions_path =
            ConfigurationFile::default().additional_instructions_path(Path::new("/home/mario"));

        // Verify
        assert_eq!(
            additional_instructions_path,
            ConfigurationDirectory::of_home(Path::new("/home/mario")).additional_instructions_file()
        );
    }
}
