use cyrano_settings::SetupWizardOutcome;

/// What the setup wizard's process tells the desktop app.
pub(crate) enum SetupEvent {
    /// The wizard saved the configuration for the first try: the desktop app
    /// starts with it, or, once running, applies it.
    ConfigurationReady,
    Ended(SetupWizardOutcome),
}
