use std::fs::{DirBuilder, OpenOptions};
use std::io::{ErrorKind, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

use uuid::Uuid;

use crate::exclude_from_backups::exclude_from_backups;

/// The file of the memory's directory that names its generation. Its name
/// is no memory record's, which `<seconds>-<random>` names.
const MEMORY_GENERATION_FILE: &str = ".memory-id";

/// Which making of the memory's directory a memory record started in: a
/// random ID that the directory keeps from when it is made until it is
/// forgotten. A record writes only into the generation it started in, so
/// that a query still in flight when the memory was forgotten never writes
/// its record back into the directory that a later AI support session made
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MemoryGeneration(String);

impl MemoryGeneration {
    /// The generation of the memory's `directory`, which it makes, readable
    /// by the user alone and excluded from backups, with a generation of its
    /// own when it has none. A directory that cannot be excluded is an error,
    /// so that no record writes its session summary or its screenshots where
    /// a backup takes them. On Windows, which gives files no mode, the
    /// directory and its files take the access list of the user's Local
    /// AppData, which already lets only the user, the system and the
    /// administrators in.
    pub(crate) fn make(directory: &Path) -> std::io::Result<MemoryGeneration> {
        let mut directory_builder = DirBuilder::new();
        directory_builder.recursive(true);
        #[cfg(unix)]
        directory_builder.mode(0o700);
        directory_builder.create(directory)?;
        exclude_from_backups(directory)?;
        match MemoryGeneration::of(directory) {
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            read => return read,
        }
        // Written whole beside the file, then linked to its name, which
        // only one of two records starting at once gets: the other reads it.
        let new_generation = Uuid::new_v4().to_string();
        let new_file = directory.join(format!("{MEMORY_GENERATION_FILE}.{new_generation}"));
        let mut open_options = OpenOptions::new();
        open_options.write(true).create_new(true);
        #[cfg(unix)]
        open_options.mode(0o600);
        let mut file = open_options.open(&new_file)?;
        file.write_all(new_generation.as_bytes())?;
        let linked = std::fs::hard_link(&new_file, directory.join(MEMORY_GENERATION_FILE));
        std::fs::remove_file(&new_file)?;
        match linked {
            Ok(()) => Ok(MemoryGeneration(new_generation)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => MemoryGeneration::of(directory),
            Err(error) => Err(error),
        }
    }

    /// The generation of the memory's `directory` now: none, as NotFound,
    /// once it is forgotten.
    pub(crate) fn of(directory: &Path) -> std::io::Result<MemoryGeneration> {
        std::fs::read_to_string(directory.join(MEMORY_GENERATION_FILE))
            .map(|generation| MemoryGeneration(generation.trim().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generation_of_a_made_directory_is_kept() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory_directory = temporary_directory.path().join("memory");
        let made_generation = MemoryGeneration::make(&memory_directory).unwrap();

        // Exercise
        let generation = MemoryGeneration::make(&memory_directory);

        // Verify
        assert_eq!(generation.ok(), Some(made_generation));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_made_memory_directory_is_excluded_from_backups() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let memory_directory = temporary_directory.path().join("memory");

        // Exercise
        MemoryGeneration::make(&memory_directory).unwrap();

        // Verify
        // The temporary directory is one that Time Machine skips anyway, so
        // `tmutil isexcluded` would pass without the mark: read the extended
        // attribute that the resource value sets, which Time Machine honours
        // wherever the directory is.
        let attribute_names = std::process::Command::new("xattr").arg(&memory_directory).output().unwrap().stdout;
        assert!(
            String::from_utf8_lossy(&attribute_names)
                .lines()
                .any(|attribute_name| attribute_name == "com.apple.metadata:com_apple_backup_excludeItem")
        );
    }
}
