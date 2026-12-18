use std::time::Duration;

use crate::RequirementError;

/// Tells how long ago the user last pressed a key, in any application:
/// whether the screen that a look sent may have changed through the keyboard
/// before its answer, which is then out of date. The pointer's buttons and
/// wheel need no observer: the overlay catches them while a look awaits its
/// answer.
pub trait KeyObserver: Send {
    /// `None` when the user has pressed none since the observer started.
    fn since_last_key_press(&self) -> Result<Option<Duration>, RequirementError>;
}
