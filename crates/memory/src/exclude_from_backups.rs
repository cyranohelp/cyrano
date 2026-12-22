use std::path::Path;

/// Marks the memory's `directory` as excluded from backups, so that its
/// memory records, and the conversations with their screenshots that they
/// keep while the memory keeps conversations, stay on the computer: on macOS
/// from Time Machine and iCloud, through the directory's
/// `NSURLIsExcludedFromBackupKey` resource value, which holds for everything
/// inside it.
#[cfg(target_os = "macos")]
pub(crate) fn exclude_from_backups(directory: &Path) -> std::io::Result<()> {
    use objc2::runtime::AnyObject;
    use objc2_foundation::{NSNumber, NSURL, NSURLIsExcludedFromBackupKey};

    let directory_url = NSURL::from_directory_path(directory)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "the path has a NUL byte"))?;
    let excluded = NSNumber::new_bool(true);
    let excluded_value: &AnyObject = &excluded;
    // SAFETY: the key takes a boolean NSNumber, as Foundation documents it.
    unsafe { directory_url.setResourceValue_forKey_error(Some(excluded_value), NSURLIsExcludedFromBackupKey) }
        .map_err(|error| std::io::Error::other(error.localizedDescription().to_string()))
}

/// Linux has no standard way to exclude a directory from every backup tool,
/// each of which has its own rules: there the memory's directory is left as
/// it is. On Windows it lies in Local AppData, which neither OneDrive's
/// folder backup nor File History takes by default.
#[cfg(not(target_os = "macos"))]
pub(crate) fn exclude_from_backups(_directory: &Path) -> std::io::Result<()> {
    Ok(())
}
