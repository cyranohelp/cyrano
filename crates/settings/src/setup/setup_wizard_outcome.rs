/// How the setup wizard ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupWizardOutcome {
    /// Finished, or closed before the end.
    Closed,
    /// The user asked to restart Cyrano, after granting screen recording,
    /// which the system tells a process only when it starts. The wizard
    /// saved the configuration first, and opens again on the preferences, or
    /// on screen recording while it is still denied.
    RestartRequested,
}
