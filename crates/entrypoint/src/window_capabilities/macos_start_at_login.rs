use cyrano_configuration::ConfigurationDirectory;
use cyrano_settings::{StartAtLogin, StartAtLoginProblem};
use objc2_service_management::{SMAppService, SMAppServiceStatus};

use crate::window_capabilities::runs_from_applications::runs_from_applications;

/// Start at login on macOS: the app's login item, `SMAppService.mainApp`,
/// which System Settings → General → Login Items lists and switches too. Only
/// an app that runs from /Applications has one here, the only place where it
/// lasts.
pub(crate) struct MacosStartAtLogin;

impl MacosStartAtLogin {
    /// Registers the login item once, as start at login is on by default, at
    /// the first start from /Applications, which the configuration
    /// directory's file marks. It is neither checked nor marked from
    /// elsewhere, so that a setup run from the disk image or a development
    /// build leaves it to the first start from /Applications. It leaves a
    /// login item that is registered already, or that the user switched off
    /// in System Settings, a choice that stays theirs, and never opens System
    /// Settings.
    pub(crate) fn register_by_default(&self, configuration_directory: &ConfigurationDirectory) {
        let login_item_registered_file = configuration_directory.login_item_registered_file();
        if !installed_in_applications() || login_item_registered_file.exists() {
            return;
        }
        let registered = match main_app_status() {
            SMAppServiceStatus::NotRegistered | SMAppServiceStatus::NotFound => register(),
            // Enabled, RequiresApproval, and any status of a later macOS: a
            // status, not an enum, which the system may extend.
            _ => Ok(()),
        };
        let marked = registered.and_then(|()| {
            let describe = |error: std::io::Error| format!("{}: {error}", login_item_registered_file.display());
            if let Some(directory) = login_item_registered_file.parent() {
                std::fs::create_dir_all(directory).map_err(describe)?;
            }
            std::fs::write(&login_item_registered_file, "").map_err(describe)
        });
        if let Err(message) = marked {
            eprintln!("cyrano: starting at login: {message}");
        }
    }
}

impl StartAtLogin for MacosStartAtLogin {
    fn is_enabled(&self) -> Result<bool, String> {
        // Outside /Applications the window leaves the switch out, as for a
        // system that cannot tell, so that it never registers a login item
        // that would not last.
        if !installed_in_applications() {
            return Err("Cyrano does not run from /Applications".to_string());
        }
        // RequiresApproval is a login item that the user switched off in
        // System Settings, and NotFound one that the system cannot find:
        // neither starts at login.
        Ok(main_app_status() == SMAppServiceStatus::Enabled)
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), StartAtLoginProblem> {
        let status = main_app_status();
        if enabled {
            if status == SMAppServiceStatus::Enabled {
                // Registering a registered service fails.
                return Ok(());
            }
            if status == SMAppServiceStatus::RequiresApproval {
                // The user switched it off in System Settings, where only they
                // can switch it on again: registering would fail. The save
                // fails too, so that the switch does not read as on before
                // macOS starts the app at login.
                // SAFETY: the method takes no argument.
                unsafe { SMAppService::openSystemSettingsLoginItems() };
                return Err(StartAtLoginProblem::RequiresSystemApproval);
            }
            return register().map_err(StartAtLoginProblem::Other);
        }
        if status == SMAppServiceStatus::NotRegistered {
            // Unregistering an unregistered service fails.
            return Ok(());
        }
        // SAFETY: the main app's service and its unregistering take no argument.
        unsafe { SMAppService::mainAppService().unregisterAndReturnError() }
            .map_err(|error| StartAtLoginProblem::Other(error.localizedDescription().to_string()))
    }
}

fn main_app_status() -> SMAppServiceStatus {
    // SAFETY: the main app's service and its status take no argument.
    unsafe { SMAppService::mainAppService().status() }
}

fn register() -> Result<(), String> {
    // SAFETY: the main app's service and its registering take no argument.
    unsafe { SMAppService::mainAppService().registerAndReturnError() }
        .map_err(|error| error.localizedDescription().to_string())
}

/// Whether this process is the app installed in /Applications.
fn installed_in_applications() -> bool {
    std::env::current_exe().is_ok_and(|executable| runs_from_applications(&executable))
}
