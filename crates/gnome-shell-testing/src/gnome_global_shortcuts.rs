use std::process::Command;

/// GNOME's schema of the applications that have global shortcuts, and the
/// relocatable one of each application's, at a path of its app ID.
const APPLICATIONS_SCHEMA: &str = "org.gnome.settings-daemon.global-shortcuts";
const APPLICATION_SCHEMA: &str = "org.gnome.settings-daemon.global-shortcuts.application";

/// What GNOME keeps of an application's global shortcuts, in its settings,
/// which persist in the desktop session's dconf from one test to the next:
/// each shortcut's ID, its description, and its triggers, as GTK writes them,
/// such as `<Shift>F12`. GNOME's dialog of the global shortcuts portal writes
/// them when the user adds the shortcuts.
pub struct GnomeGlobalShortcuts {
    app_id: String,
}

impl GnomeGlobalShortcuts {
    pub fn of_application(app_id: &str) -> GnomeGlobalShortcuts {
        GnomeGlobalShortcuts { app_id: app_id.to_string() }
    }

    /// Forgets them, as before the application's first binding.
    pub fn forget(&self) {
        gsettings(&["reset", &self.application_schema(), "shortcuts"]);
        gsettings(&["reset", APPLICATIONS_SCHEMA, "applications"]);
    }

    /// Keeps `shortcuts`, each an ID, a description and its triggers, as
    /// GNOME's dialog keeps those that the user adds.
    pub fn keep(&self, shortcuts: &[(&str, &str, &[&str])]) {
        let shortcut_texts: Vec<String> = shortcuts
            .iter()
            .map(|(shortcut_id, description, triggers)| {
                let trigger_texts: Vec<String> = triggers.iter().map(|trigger| format!("'{trigger}'")).collect();
                format!(
                    "('{shortcut_id}', {{'shortcuts': <[{}]>, 'description': <'{description}'>}})",
                    trigger_texts.join(", ")
                )
            })
            .collect();
        gsettings(&["set", &self.application_schema(), "shortcuts", &format!("[{}]", shortcut_texts.join(", "))]);
        gsettings(&["set", APPLICATIONS_SCHEMA, "applications", &format!("['{}']", self.app_id)]);
    }

    fn application_schema(&self) -> String {
        format!("{APPLICATION_SCHEMA}:/org/gnome/settings-daemon/global-shortcuts/{}/", self.app_id)
    }
}

/// Runs `gsettings` with `arguments`, in the desktop session.
fn gsettings(arguments: &[&str]) {
    let status = Command::new("gsettings").args(arguments).status().unwrap();
    assert!(status.success(), "gsettings {arguments:?} failed");
}
