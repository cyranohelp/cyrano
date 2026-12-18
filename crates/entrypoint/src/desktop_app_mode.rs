/// What the command line asks of the process.
pub(crate) enum DesktopAppMode {
    DesktopApp,
    /// Asking the running desktop app to open its settings window, or opening it.
    Settings,
    /// The settings window's own process.
    SettingsWindow,
    /// The setup wizard's own process.
    SetupWizard,
    Demo,
}
