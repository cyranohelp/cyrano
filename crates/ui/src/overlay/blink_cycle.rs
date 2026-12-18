/// One blink, and one wave of light from the eye, in seconds.
const CYCLE: f64 = 2.0;

/// How far into the cycle of the mascot's blink, and of the light it casts,
/// an animation is, from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub(super) struct BlinkCycle(f32);

impl BlinkCycle {
    /// At `time`, for an animation that starts `delay` seconds into the
    /// cycle.
    pub(super) fn at(time: f64, delay: f64) -> BlinkCycle {
        BlinkCycle(((time - delay).rem_euclid(CYCLE) / CYCLE) as f32)
    }

    pub(super) fn progress(self) -> f32 {
        self.0
    }

    /// The value now between keyframes given as (progress, value) in order,
    /// linearly in between.
    pub(super) fn keyframes(self, keyframes: &[(f32, f32)]) -> f32 {
        keyframes
            .windows(2)
            .find(|pair| self.0 <= pair[1].0)
            .map(|pair| {
                let ((from_progress, from_value), (to_progress, to_value)) = (pair[0], pair[1]);
                from_value + (to_value - from_value) * (self.0 - from_progress) / (to_progress - from_progress)
            })
            .unwrap_or(keyframes[keyframes.len() - 1].1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halfway_between_two_keyframes_the_value_is_halfway_between_theirs() {
        // Setup SUT
        let blink_cycle = BlinkCycle::at(0.6, 0.0);

        // Exercise
        let value = blink_cycle.keyframes(&[(0.0, 0.0), (0.2, 1.0), (0.4, 0.0)]);

        // Verify
        assert!((value - 0.5).abs() < 1e-4);
    }

    #[test]
    fn a_delayed_animation_starts_its_cycle_after_the_delay() {
        // Exercise
        let blink_cycle = BlinkCycle::at(2.1, 0.1);

        // Verify
        assert!(blink_cycle.progress().abs() < 1e-4);
    }
}
