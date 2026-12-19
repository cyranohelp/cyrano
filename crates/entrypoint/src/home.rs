use std::path::PathBuf;

/// The variable that names the user's home: on Windows, their profile.
#[cfg(unix)]
const HOME_VARIABLE: &str = "HOME";
#[cfg(windows)]
const HOME_VARIABLE: &str = "USERPROFILE";

/// The user's home, which holds the configuration directory.
pub(crate) fn home() -> Result<PathBuf, String> {
    std::env::var_os(HOME_VARIABLE).map(PathBuf::from).ok_or(format!("{HOME_VARIABLE} is not set"))
}
