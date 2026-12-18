use std::path::{Path, PathBuf};
use std::process::Command;

use crate::diagnostics::log_file::LogFile;

/// Starts Cyrano again, with `arguments`, and leaves it running. Inside an
/// application bundle, the system starts it, as it starts an application
/// from the Finder, so that the new process is the bundle's own and not this
/// one's child, which the system would end with it.
pub(crate) fn relaunch(arguments: &[&str]) -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|error| format!("the desktop app's executable: {error}"))?;
    let describe = |error: std::io::Error| format!("starting Cyrano again: {error}");
    match application_bundle(&executable) {
        Some(application_bundle) => {
            // `-n` starts a new instance beside this one, which then ends.
            let open_status = Command::new("open")
                .arg("-n")
                .arg(application_bundle)
                .arg("--args")
                .args(arguments)
                .stderr(LogFile::standard_error_for_child())
                .status()
                .map_err(describe)?;
            if open_status.success() {
                Ok(())
            } else {
                Err(format!("starting Cyrano again: open ended with {open_status}"))
            }
        }
        None => Command::new(executable)
            .args(arguments)
            .stderr(LogFile::standard_error_for_child())
            .spawn()
            .map(|_child| ())
            .map_err(describe),
    }
}

/// The application bundle that holds `executable`, if any.
fn application_bundle(executable: &Path) -> Option<PathBuf> {
    executable
        .ancestors()
        .find(|ancestor| ancestor.extension().is_some_and(|extension| extension == "app"))
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_executable_inside_a_bundle_has_that_bundle() {
        // Setup SUT
        let executable = Path::new("/Applications/Cyrano.app/Contents/MacOS/cyrano");

        // Exercise
        let found_bundle = application_bundle(executable);

        // Verify
        assert_eq!(found_bundle, Some(PathBuf::from("/Applications/Cyrano.app")));
    }

    #[test]
    fn an_executable_outside_a_bundle_has_none() {
        // Setup SUT
        let executable = Path::new("/home/someone/.cargo/bin/cyrano");

        // Exercise
        let found_bundle = application_bundle(executable);

        // Verify
        assert_eq!(found_bundle, None);
    }
}
