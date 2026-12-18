use std::path::Path;

/// Whether `executable` is that of an app bundle in /Applications. Only such
/// an app keeps a login item and installs updates: one started from the disk
/// image, or from the copy that Gatekeeper translocates, would leave a login
/// item for an app that is gone or moves, or update a copy that the next start
/// does not run, and a development build must never do either on the
/// developer's Mac.
pub(crate) fn runs_from_applications(executable: &Path) -> bool {
    let macos_directory = executable.parent().filter(|macos_directory| macos_directory.ends_with("Contents/MacOS"));
    // Contents, then the bundle.
    macos_directory.and_then(Path::parent).and_then(Path::parent).is_some_and(|app_bundle| {
        app_bundle.extension().is_some_and(|extension| extension == "app") && app_bundle.starts_with("/Applications")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_in_applications_runs_from_applications() {
        // Exercise
        let installed = runs_from_applications(Path::new("/Applications/Cyrano.app/Contents/MacOS/cyrano"));

        // Verify
        assert!(installed);
    }

    #[test]
    fn an_app_on_the_mounted_disk_image_does_not_run_from_applications() {
        // Exercise
        let installed = runs_from_applications(Path::new("/Volumes/Cyrano/Cyrano.app/Contents/MacOS/cyrano"));

        // Verify
        assert!(!installed);
    }

    #[test]
    fn a_translocated_app_does_not_run_from_applications() {
        // Exercise
        let installed = runs_from_applications(Path::new(
            "/private/var/folders/xy/T/AppTranslocation/0F1E/d/Cyrano.app/Contents/MacOS/cyrano",
        ));

        // Verify
        assert!(!installed);
    }

    #[test]
    fn a_development_build_does_not_run_from_applications() {
        // Exercise
        let installed = runs_from_applications(Path::new("/Users/anna/cyrano/target/release/cyrano"));

        // Verify
        assert!(!installed);
    }
}
