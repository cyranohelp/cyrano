use std::io::ErrorKind;
use std::path::Path;

/// The template of the guidance model's instructions, which the user may
/// edit in the settings window. Words in braces, such as `{language_name}`,
/// are replaced for each AI support session.
pub struct GuidanceInstructions;

impl GuidanceInstructions {
    /// The template that Cyrano ships. `.oxfmtrc.json` leaves its file alone:
    /// its lines are the model's text, and the user edits them unwrapped.
    pub const DEFAULT: &str = include_str!("default_guidance_instructions.md");

    /// The template in the file at `path`, or the default when there is
    /// none or it is blank: the model cannot guide without instructions.
    pub fn load(path: &Path) -> Result<String, String> {
        match std::fs::read_to_string(path) {
            Ok(template) if template.trim().is_empty() => Ok(GuidanceInstructions::DEFAULT.to_string()),
            Ok(template) => Ok(template),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(GuidanceInstructions::DEFAULT.to_string()),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }

    /// Writes `template` to the file at `path`, and creates its directory.
    /// The default template, or a blank one, removes the file instead, so
    /// that the user gets the default of later versions.
    pub fn save(template: &str, path: &Path) -> Result<(), String> {
        let describe = |error: std::io::Error| format!("{}: {error}", path.display());
        if template == GuidanceInstructions::DEFAULT || template.trim().is_empty() {
            return match std::fs::remove_file(path) {
                Err(error) if error.kind() != ErrorKind::NotFound => Err(describe(error)),
                Ok(()) | Err(_) => Ok(()),
            };
        }
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory).map_err(describe)?;
        }
        std::fs::write(path, template).map_err(describe)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_gives_the_default_template() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();

        // Exercise
        let template = GuidanceInstructions::load(&temporary_directory.path().join("guidance-instructions.md"));

        // Verify
        assert_eq!(template, Ok(GuidanceInstructions::DEFAULT.to_string()));
    }

    #[test]
    fn an_edited_template_saved_and_loaded_back_is_identical() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("cyrano").join("guidance-instructions.md");

        // Exercise
        GuidanceInstructions::save("Guide the user in {language_name}.", &path).unwrap();
        let template = GuidanceInstructions::load(&path);

        // Verify
        assert_eq!(template, Ok("Guide the user in {language_name}.".to_string()));
    }

    #[test]
    fn saving_the_default_template_removes_the_file() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("guidance-instructions.md");
        std::fs::write(&path, "Guide the user.").unwrap();

        // Exercise
        GuidanceInstructions::save(GuidanceInstructions::DEFAULT, &path).unwrap();

        // Verify
        assert!(!path.exists());
    }

    #[test]
    fn saving_a_blank_template_removes_the_file() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("guidance-instructions.md");
        std::fs::write(&path, "Guide the user.").unwrap();

        // Exercise
        GuidanceInstructions::save("  \n", &path).unwrap();

        // Verify
        assert!(!path.exists());
    }

    #[test]
    fn a_blank_file_gives_the_default_template() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let path = temporary_directory.path().join("guidance-instructions.md");
        std::fs::write(&path, "\n").unwrap();

        // Exercise
        let template = GuidanceInstructions::load(&path);

        // Verify
        assert_eq!(template, Ok(GuidanceInstructions::DEFAULT.to_string()));
    }
}
