use cyrano_ai_support_session::RequirementError;
use xcap::Monitor;

/// The monitor that xcap captures: the primary one, or else the first.
pub(crate) fn primary_monitor() -> Result<Monitor, RequirementError> {
    let monitors = Monitor::all().map_err(describe)?;
    let primary_monitor = monitors.iter().find(|monitor| monitor.is_primary().unwrap_or(false)).cloned();
    primary_monitor.or_else(|| monitors.into_iter().next()).ok_or_else(|| RequirementError::new("there is no display"))
}

pub(crate) fn describe(error: xcap::XCapError) -> RequirementError {
    RequirementError::new(format!("screen capture: {error}"))
}
