use std::path::{Path, PathBuf};

use crate::{
    AiProvider, ConfigurationDirectory, ConfigurationFile, GeminiOptions, GuidanceInstructions, Language, MemoryPeriod,
    OpenAiOptions, RelayUrl, Shortcut, ShortcutMode, UpdateInstallation,
};

/// The validated configuration that the desktop app reads at start.
#[derive(Clone, Debug, PartialEq)]
pub struct Configuration {
    /// What the user sees and hears.
    pub language: Language,
    /// Whether the desktop app reads its steps and messages aloud.
    pub read_aloud: bool,
    /// Whether the desktop app plays its sound effects, but for the ringtone
    /// of a helper call, which plays either way.
    pub sound_effects: bool,
    /// The configured shortcut that asks for help, or the default one.
    pub shortcut: Shortcut,
    pub shortcut_mode: ShortcutMode,
    pub additional_instructions_path: PathBuf,
    pub ai_provider: AiProvider,
    /// How the desktop app uses OpenAI with the user's own provider key.
    pub openai_options: OpenAiOptions,
    /// How the desktop app uses Gemini with the user's own provider key.
    pub gemini_options: GeminiOptions,
    /// The template of the guidance model's instructions: the user's, or
    /// the default.
    pub guidance_instructions: String,
    /// For how long the memory keeps each AI support session's memory record.
    pub memory_period: MemoryPeriod,
    /// Whether each memory record also keeps its conversation, screenshots
    /// included, for diagnosis.
    pub memory_keeps_conversations: bool,
    pub memory_directory: PathBuf,
    /// The configured relay server, or Cyrano's.
    pub relay_url: RelayUrl,
    /// On macOS, whether a newer release installs by itself or once the user
    /// says yes.
    pub update_installation: UpdateInstallation,
}

impl Configuration {
    /// Reads `config.toml` at `path`, as [`ConfigurationFile::load`] does: a
    /// missing file is the defaults, and a file that cannot be read or
    /// parsed is an error. The guidance instructions and the memory are in the configuration
    /// directory of `home`.
    pub fn load(path: &Path, home: &Path) -> Result<Configuration, String> {
        let configuration_file = ConfigurationFile::load(path)?;
        let configuration_directory = ConfigurationDirectory::of_home(home);
        let guidance_instructions = GuidanceInstructions::load(&configuration_directory.guidance_instructions_file())?;
        Ok(Configuration::of_file(&configuration_file, home, &configuration_directory, guidance_instructions))
    }

    fn of_file(
        configuration_file: &ConfigurationFile,
        home: &Path,
        configuration_directory: &ConfigurationDirectory,
        guidance_instructions: String,
    ) -> Configuration {
        Configuration {
            language: configuration_file.language(),
            read_aloud: configuration_file.read_aloud.unwrap_or(true),
            sound_effects: configuration_file.sound_effects.unwrap_or(true),
            shortcut: configuration_file.shortcut.unwrap_or(Shortcut::DEFAULT),
            shortcut_mode: configuration_file.shortcut_mode.unwrap_or_default(),
            additional_instructions_path: configuration_file.additional_instructions_path(home),
            ai_provider: configuration_file.ai_provider.unwrap_or_default(),
            openai_options: OpenAiOptions::of_file(configuration_file),
            gemini_options: GeminiOptions::of_file(configuration_file),
            guidance_instructions,
            memory_period: configuration_file.memory_days.unwrap_or_default(),
            memory_keeps_conversations: configuration_file.memory_keeps_conversations.unwrap_or(false),
            memory_directory: configuration_directory.memory_directory(),
            relay_url: configuration_file.relay_url.clone().unwrap_or_default(),
            update_installation: configuration_file.update_installation.unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use keyboard_types::{Code, Modifiers};

    use super::*;

    /// Writes `text` as `config.toml` in a directory of its own, the home
    /// too, and loads it.
    fn load_text(text: &str) -> Result<Configuration, String> {
        let home = tempfile::tempdir().unwrap();
        let configuration_path = home.path().join("config.toml");
        std::fs::write(&configuration_path, text).unwrap();
        Configuration::load(&configuration_path, home.path())
    }

    #[test]
    fn a_chosen_language_is_the_language() {
        // Exercise
        let configuration = load_text("language = \"lt\"\n").unwrap();

        // Verify
        assert_eq!(configuration.language, Language::Lithuanian);
    }

    #[test]
    fn an_unknown_language_is_an_error() {
        // Exercise and verify
        assert!(load_text("language = \"nl\"\n").is_err());
    }

    #[test]
    fn an_empty_file_reads_aloud() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert!(configuration.read_aloud);
    }

    #[test]
    fn turning_reading_aloud_off_is_read() {
        // Exercise
        let configuration = load_text("read_aloud = false\n").unwrap();

        // Verify
        assert!(!configuration.read_aloud);
    }

    #[test]
    fn an_empty_file_plays_the_sound_effects() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert!(configuration.sound_effects);
    }

    #[test]
    fn turning_the_sound_effects_off_is_read() {
        // Exercise
        let configuration = load_text("sound_effects = false\n").unwrap();

        // Verify
        assert!(!configuration.sound_effects);
    }

    #[test]
    fn an_empty_file_installs_updates_automatically() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert_eq!(configuration.update_installation, UpdateInstallation::Automatic);
    }

    #[test]
    fn asking_before_installing_updates_is_read() {
        // Exercise
        let configuration = load_text("update_installation = \"ask\"\n").unwrap();

        // Verify
        assert_eq!(configuration.update_installation, UpdateInstallation::Ask);
    }

    #[test]
    fn an_unknown_update_installation_is_an_error() {
        // Exercise and verify
        assert!(load_text("update_installation = \"never\"\n").is_err());
    }

    #[test]
    fn an_empty_file_remembers_for_seven_days() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert_eq!(configuration.memory_period, MemoryPeriod::SevenDays);
    }

    #[test]
    fn an_empty_file_keeps_no_conversations_in_the_memory() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert!(!configuration.memory_keeps_conversations);
    }

    #[test]
    fn turning_on_keeping_the_memorys_conversations_is_read() {
        // Exercise
        let configuration = load_text("memory_keeps_conversations = true\n").unwrap();

        // Verify
        assert!(configuration.memory_keeps_conversations);
    }

    #[test]
    fn an_empty_file_chooses_openai_as_the_ai_provider() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert_eq!(configuration.ai_provider, AiProvider::OpenAi);
    }

    #[cfg(not(windows))]
    #[test]
    fn a_file_without_a_shortcut_gives_f12() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert_eq!(configuration.shortcut, Shortcut { modifiers: Modifiers::empty(), code: Code::F12 });
    }

    #[cfg(windows)]
    #[test]
    fn on_windows_a_file_without_a_shortcut_gives_f8() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert_eq!(configuration.shortcut, Shortcut { modifiers: Modifiers::empty(), code: Code::F8 });
    }

    #[test]
    fn a_file_without_a_relay_url_gives_cyranos_relay_server() {
        // Exercise
        let configuration = load_text("").unwrap();

        // Verify
        assert_eq!(configuration.relay_url.as_str(), "wss://relay.cyrano.help");
    }

    #[test]
    fn a_relay_url_that_is_not_a_websocket_url_is_an_error() {
        // Exercise and verify
        assert!(load_text("relay_url = \"https://relay.example.org\"\n").is_err());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_error() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();

        // Exercise
        let directory_path = home.path();
        let configuration = Configuration::load(directory_path, home.path());

        // Verify
        assert!(configuration.is_err());
    }

    #[test]
    fn a_shortcut_that_is_not_a_key_combination_is_an_error() {
        // Exercise and verify
        assert!(load_text("shortcut = \"Ctrl+Banana\"\n").is_err());
    }
}
