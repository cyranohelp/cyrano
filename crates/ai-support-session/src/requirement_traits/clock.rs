use std::time::Duration;

/// The AI support session's only source of time.
pub trait Clock: Send {
    /// The time elapsed since an arbitrary fixed origin. It never goes back.
    fn now(&self) -> Duration;
}
