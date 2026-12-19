use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use cyrano_configuration::{
    ConfigurationDirectory, ConfigurationFile, GuidanceInstructions, KeyedAiProvider, ProviderKey, Shortcut,
};

use crate::provider_key::provider_key_field::ProviderKeyField;
use crate::save_outcome::SaveOutcome;
use crate::start_at_login_field::StartAtLoginField;
use crate::{StartAtLogin, StartAtLoginProblem};

/// What the window edits: the configuration file, with the shortcut as the
/// text being typed, the additional instructions, the guidance instructions, the
/// provider keys, and start at login.
#[derive(Clone, PartialEq)]
pub(crate) struct SettingsForm {
    pub(crate) configuration_file: ConfigurationFile,
    /// The shortcut that asks for help: blank keeps the default one.
    pub(crate) shortcut: String,
    /// `None` when they could not be read. The window then neither shows nor
    /// saves them, so that saving never replaces instructions it has not read.
    pub(crate) additional_instructions: Option<String>,
    /// The template, or `None` when it could not be read, like the additional instructions.
    pub(crate) guidance_instructions: Option<String>,
    pub(crate) openai_provider_key: ProviderKeyField,
    pub(crate) gemini_provider_key: ProviderKeyField,
    /// `None` in the setup wizard, which leaves start at login as it is, and
    /// when the system could not tell.
    pub(crate) start_at_login: Option<StartAtLoginField>,
}

/// The typed shortcut is not a key combination, and cannot be saved.
#[derive(Debug, PartialEq, Eq)]
struct InvalidShortcut;

impl SettingsForm {
    /// The form of the files under `home`, with what `start_at_login` holds
    /// when given, and whether `config.toml` could not be read, in which case
    /// it starts from the default configuration, until a save replaces the
    /// file. A missing file is the default.
    pub(crate) fn load(home: &Path, start_at_login: Option<Arc<dyn StartAtLogin>>) -> (SettingsForm, bool) {
        let openai_provider_key = load_provider_key(KeyedAiProvider::OpenAi);
        let gemini_provider_key = load_provider_key(KeyedAiProvider::Gemini);
        SettingsForm::load_with_provider_keys(home, start_at_login, openai_provider_key, gemini_provider_key)
    }

    /// As `load`, with the provider keys already read from the keychain, or
    /// `None` when they could not be, so that tests leave the keychain alone.
    fn load_with_provider_keys(
        home: &Path,
        start_at_login: Option<Arc<dyn StartAtLogin>>,
        openai_provider_key: Option<String>,
        gemini_provider_key: Option<String>,
    ) -> (SettingsForm, bool) {
        let configuration_directory = ConfigurationDirectory::of_home(home);
        let guidance_instructions = GuidanceInstructions::load(&configuration_directory.guidance_instructions_file())
            .map_err(|problem| eprintln!("cyrano: the settings: {problem}"))
            .ok();
        let start_at_login_field = start_at_login.and_then(StartAtLoginField::read);
        let (mut settings_form, configuration_load_failed) =
            match ConfigurationFile::load(&configuration_directory.configuration_file()) {
                Ok(configuration_file) => {
                    let additional_instructions =
                        load_additional_instructions(&configuration_file.additional_instructions_path(home));
                    let settings_form = SettingsForm::of_file(
                        configuration_file,
                        additional_instructions,
                        guidance_instructions,
                        openai_provider_key,
                        gemini_provider_key,
                    );
                    (settings_form, false)
                }
                Err(problem) => {
                    eprintln!("cyrano: the settings: {problem}");
                    // Without the configuration, where the additional instructions are is unknown.
                    let settings_form = SettingsForm::of_file(
                        ConfigurationFile::default(),
                        None,
                        guidance_instructions,
                        openai_provider_key,
                        gemini_provider_key,
                    );
                    (settings_form, true)
                }
            };
        settings_form.start_at_login = start_at_login_field;
        (settings_form, configuration_load_failed)
    }

    /// The form of `configuration_file` and the texts and keys given, without
    /// start at login.
    pub(crate) fn of_file(
        configuration_file: ConfigurationFile,
        additional_instructions: Option<String>,
        guidance_instructions: Option<String>,
        openai_provider_key: Option<String>,
        gemini_provider_key: Option<String>,
    ) -> SettingsForm {
        SettingsForm {
            shortcut: configuration_file.shortcut.map(|shortcut| shortcut.to_string()).unwrap_or_default(),
            additional_instructions,
            guidance_instructions,
            openai_provider_key: ProviderKeyField::of_key(KeyedAiProvider::OpenAi, openai_provider_key),
            gemini_provider_key: ProviderKeyField::of_key(KeyedAiProvider::Gemini, gemini_provider_key),
            start_at_login: None,
            configuration_file,
        }
    }

    /// The field of the key of `keyed_ai_provider`.
    pub(crate) fn provider_key_field(&mut self, keyed_ai_provider: KeyedAiProvider) -> &mut ProviderKeyField {
        match keyed_ai_provider {
            KeyedAiProvider::OpenAi => &mut self.openai_provider_key,
            KeyedAiProvider::Gemini => &mut self.gemini_provider_key,
        }
    }

    /// The file to save, with the typed shortcut parsed into it.
    fn to_file(&self) -> Result<ConfigurationFile, InvalidShortcut> {
        let mut configuration_file = self.configuration_file.clone();
        configuration_file.shortcut = typed_shortcut(&self.shortcut)?;
        Ok(configuration_file)
    }

    /// Writes the configuration file at `configuration_path` and, when the
    /// form holds them, the additional instructions, where the configuration puts them
    /// under `home`, the guidance instructions, each provider key that
    /// changed, and start at login when it changed.
    pub(crate) fn save(&mut self, configuration_path: &Path, home: &Path) -> SaveOutcome {
        let configuration_file = match self.to_file() {
            Ok(configuration_file) => configuration_file,
            Err(InvalidShortcut) => return SaveOutcome::InvalidShortcut,
        };
        let guidance_instructions_path = ConfigurationDirectory::of_home(home).guidance_instructions_file();
        let saved = configuration_file
            .save(configuration_path)
            .and_then(|()| match &self.additional_instructions {
                Some(additional_instructions) => save_additional_instructions(
                    &configuration_file.additional_instructions_path(home),
                    additional_instructions,
                ),
                None => Ok(()),
            })
            .and_then(|()| match &self.guidance_instructions {
                Some(template) => GuidanceInstructions::save(template, &guidance_instructions_path),
                None => Ok(()),
            })
            .and_then(|()| self.openai_provider_key.save())
            .and_then(|()| self.gemini_provider_key.save());
        if let Err(message) = saved {
            return SaveOutcome::Failed(message);
        }
        match self.start_at_login.as_mut().map_or(Ok(()), StartAtLoginField::save) {
            Ok(()) => SaveOutcome::Saved,
            Err(StartAtLoginProblem::NoAutostartEntry) => SaveOutcome::NoAutostartEntry,
            Err(StartAtLoginProblem::NoRunValue) => SaveOutcome::NoRunValue,
            Err(StartAtLoginProblem::RequiresSystemApproval) => SaveOutcome::RequiresSystemApproval,
            Err(StartAtLoginProblem::Other(message)) => SaveOutcome::Failed(message),
        }
    }
}

/// The shortcut of `typed_text`, or `None` for a blank one, which keeps the
/// default.
fn typed_shortcut(typed_text: &str) -> Result<Option<Shortcut>, InvalidShortcut> {
    match typed_text.trim() {
        "" => Ok(None),
        shortcut => shortcut.parse::<Shortcut>().map(Some).map_err(|_| InvalidShortcut),
    }
}

/// The additional instructions at `additional_instructions_path`, empty when there are none
/// yet, or `None` when they cannot be read.
fn load_additional_instructions(additional_instructions_path: &Path) -> Option<String> {
    match std::fs::read_to_string(additional_instructions_path) {
        Ok(additional_instructions) => Some(additional_instructions),
        Err(error) if error.kind() == ErrorKind::NotFound => Some(String::new()),
        Err(error) => {
            eprintln!("cyrano: the settings: {}: {error}", additional_instructions_path.display());
            None
        }
    }
}

/// The key of `keyed_ai_provider` in the keychain: blank when there is none,
/// or `None` when the keychain could not be read.
fn load_provider_key(keyed_ai_provider: KeyedAiProvider) -> Option<String> {
    ProviderKey::load(keyed_ai_provider)
        .map(Option::unwrap_or_default)
        .map_err(|problem| eprintln!("cyrano: the settings: {problem}"))
        .ok()
}

fn save_additional_instructions(
    additional_instructions_path: &Path,
    additional_instructions: &str,
) -> Result<(), String> {
    let describe = |error: std::io::Error| format!("{}: {error}", additional_instructions_path.display());
    if let Some(directory) = additional_instructions_path.parent() {
        std::fs::create_dir_all(directory).map_err(describe)?;
    }
    std::fs::write(additional_instructions_path, additional_instructions).map_err(describe)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use cyrano_configuration::{ConfigurationDirectory, LanguagePreference, ShortcutMode};

    use super::*;

    /// A system on which the desktop app starts at login, which records the
    /// changes it was asked for.
    struct RecordingStartAtLogin {
        requested_changes: Mutex<Vec<bool>>,
    }

    impl StartAtLogin for RecordingStartAtLogin {
        fn is_enabled(&self) -> Result<bool, String> {
            Ok(true)
        }

        fn set_enabled(&self, enabled: bool) -> Result<(), StartAtLoginProblem> {
            self.requested_changes.lock().unwrap().push(enabled);
            Ok(())
        }
    }

    #[test]
    fn a_file_put_in_the_form_comes_back_out_identical() {
        // Setup SUT
        let configuration_file = ConfigurationFile {
            language: Some(LanguagePreference::English),
            read_aloud: Some(false),
            shortcut: Some("Ctrl+Alt+KeyH".parse().unwrap()),
            shortcut_mode: Some(ShortcutMode::PressTwice),
            ..ConfigurationFile::default()
        };

        // Exercise
        let form_file =
            SettingsForm::of_file(configuration_file.clone(), Some(String::new()), None, None, None).to_file();

        // Verify
        assert_eq!(form_file, Ok(configuration_file));
    }

    #[test]
    fn a_shortcut_that_is_not_a_key_combination_is_an_error() {
        // Setup SUT
        let mut settings_form =
            SettingsForm::of_file(ConfigurationFile::default(), Some(String::new()), None, None, None);

        // Exercise
        settings_form.shortcut = "Ctrl+H".to_string();
        let configuration_file = settings_form.to_file();

        // Verify
        assert_eq!(configuration_file, Err(InvalidShortcut));
    }

    #[test]
    fn a_blank_shortcut_keeps_the_default() {
        // Setup SUT
        let mut settings_form =
            SettingsForm::of_file(ConfigurationFile::default(), Some(String::new()), None, None, None);

        // Exercise
        settings_form.shortcut = "  ".to_string();
        let configuration_file = settings_form.to_file().unwrap();

        // Verify
        assert_eq!(configuration_file.shortcut, None);
    }

    #[test]
    fn saving_a_form_with_additional_instructions_writes_them_to_their_file() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());

        // Exercise
        let mut settings_form = SettingsForm::of_file(
            ConfigurationFile::default(),
            Some("The printer is in the hall.".to_string()),
            None,
            None,
            None,
        );
        settings_form.save(&configuration_directory.configuration_file(), home.path());

        // Verify
        let additional_instructions =
            std::fs::read_to_string(configuration_directory.additional_instructions_file()).unwrap();
        assert_eq!(additional_instructions, "The printer is in the hall.");
    }

    #[test]
    fn saving_a_form_keeps_the_memory_keeping_conversations() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_path = ConfigurationDirectory::of_home(home.path()).configuration_file();

        // Exercise
        let mut settings_form = SettingsForm::of_file(
            ConfigurationFile { memory_keeps_conversations: Some(true), ..ConfigurationFile::default() },
            None,
            None,
            None,
            None,
        );
        settings_form.save(&configuration_path, home.path());

        // Verify
        let configuration_file = ConfigurationFile::load(&configuration_path).unwrap();
        assert_eq!(configuration_file.memory_keeps_conversations, Some(true));
    }

    #[test]
    fn saving_edited_guidance_instructions_writes_them_to_their_file() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());

        // Exercise
        let mut settings_form = SettingsForm::of_file(
            ConfigurationFile::default(),
            None,
            Some("Guide the user in {language_name}.".to_string()),
            None,
            None,
        );
        settings_form.save(&configuration_directory.configuration_file(), home.path());

        // Verify
        let template = std::fs::read_to_string(configuration_directory.guidance_instructions_file()).unwrap();
        assert_eq!(template, "Guide the user in {language_name}.");
    }

    #[test]
    fn saving_a_form_whose_additional_instructions_could_not_be_read_leaves_their_file_unchanged() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let configuration_directory = ConfigurationDirectory::of_home(home.path());
        std::fs::create_dir_all(configuration_directory.additional_instructions_file().parent().unwrap()).unwrap();
        std::fs::write(configuration_directory.additional_instructions_file(), "The printer is in the hall.").unwrap();

        // Exercise
        let mut settings_form = SettingsForm::of_file(ConfigurationFile::default(), None, None, None, None);
        settings_form.save(&configuration_directory.configuration_file(), home.path());

        // Verify
        let additional_instructions =
            std::fs::read_to_string(configuration_directory.additional_instructions_file()).unwrap();
        assert_eq!(additional_instructions, "The printer is in the hall.");
    }

    #[test]
    fn saving_a_loaded_form_with_start_at_login_switched_off_turns_it_off() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();
        let start_at_login = Arc::new(RecordingStartAtLogin { requested_changes: Mutex::new(Vec::new()) });
        let (mut settings_form, _configuration_load_failed) =
            SettingsForm::load_with_provider_keys(home.path(), Some(start_at_login.clone()), None, None);
        let configuration_path = ConfigurationDirectory::of_home(home.path()).configuration_file();

        // Exercise
        settings_form.start_at_login.as_mut().unwrap().enabled = false;
        settings_form.save(&configuration_path, home.path());

        // Verify
        assert_eq!(*start_at_login.requested_changes.lock().unwrap(), vec![false]);
    }
}
