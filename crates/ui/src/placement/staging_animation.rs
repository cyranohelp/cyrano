use crate::cubic_bezier_easing::CubicBezierEasing;
use crate::placement::staging::Staging;

/// How long the panel and the mascot take to move, in seconds.
const MOVE_DURATION: f64 = 1.0;
/// The canvas's easing, `cubic-bezier(0.45, 0, 0.2, 1)`: a slow start and a
/// long, soft landing.
const EASING: CubicBezierEasing = CubicBezierEasing { x1: 0.45, y1: 0.0, x2: 0.2, y2: 1.0 };

/// Moves the staging to each new aim over a second.
pub(crate) struct StagingAnimation {
    from: Staging,
    to: Staging,
    started_at: f64,
}

impl StagingAnimation {
    /// Standing still at `staging`.
    pub(crate) fn at(staging: Staging) -> StagingAnimation {
        StagingAnimation { from: staging, to: staging, started_at: f64::NEG_INFINITY }
    }

    /// Sets where the staging goes. A new aim starts a move from wherever it
    /// is at `time`.
    pub(crate) fn aim(&mut self, staging: Staging, time: f64) {
        if staging != self.to {
            self.from = self.current(time);
            self.to = staging;
            self.started_at = time;
        }
    }

    pub(crate) fn current(&self, time: f64) -> Staging {
        let progress = ((time - self.started_at) / MOVE_DURATION).clamp(0.0, 1.0) as f32;
        self.from.lerp(&self.to, EASING.ease(progress))
    }

    pub(crate) fn moving(&self, time: f64) -> bool {
        time - self.started_at < MOVE_DURATION
    }
}
