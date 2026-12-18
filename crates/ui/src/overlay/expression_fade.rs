use crate::overlay::mascot_expression::MascotExpression;

/// How long one expression takes to fade into the next, in seconds.
const CROSS_FADE: f64 = 0.3;

/// The mascot's expression as it changes: the expression he had fades into
/// the one he takes, shortly.
pub(crate) struct ExpressionFade {
    previous: MascotExpression,
    current: MascotExpression,
    /// When the current expression was taken, in the user interface's seconds.
    changed_at: f64,
}

/// Two expressions at one time of a fade, from `from` to `to` as `progress`
/// goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ExpressionBlend {
    pub(crate) from: MascotExpression,
    pub(crate) to: MascotExpression,
    pub(crate) progress: f32,
}

impl ExpressionFade {
    pub(crate) fn new() -> ExpressionFade {
        ExpressionFade {
            previous: MascotExpression::Smiling,
            current: MascotExpression::Smiling,
            changed_at: f64::NEG_INFINITY,
        }
    }

    /// Takes `expression` at `time`, fading from the expression shown then.
    pub(crate) fn aim(&mut self, expression: MascotExpression, time: f64) {
        if expression == self.current {
            return;
        }
        // An expression that changes again mid-fade starts from the one that
        // shows the most then.
        let expression_blend = self.blend(time);
        self.previous = if expression_blend.progress < 0.5 { expression_blend.from } else { expression_blend.to };
        self.current = expression;
        self.changed_at = time;
    }

    /// Shows the smiling expression at once, with no fade: the next AI support
    /// session starts as he usually is.
    pub(crate) fn reset(&mut self) {
        *self = ExpressionFade::new();
    }

    pub(crate) fn blend(&self, time: f64) -> ExpressionBlend {
        let progress = ((time - self.changed_at) / CROSS_FADE).clamp(0.0, 1.0) as f32;
        ExpressionBlend { from: self.previous, to: self.current, progress }
    }

    pub(crate) fn fading(&self, time: f64) -> bool {
        self.blend(time).progress < 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halfway_through_the_fade_the_blend_is_halfway_from_the_old_expression_to_the_new() {
        // Setup SUT
        let mut expression_fade = ExpressionFade::new();
        expression_fade.aim(MascotExpression::Worried, 10.0);

        // Exercise
        let expression_blend = expression_fade.blend(10.0 + CROSS_FADE / 2.0);

        // Verify
        assert_eq!(
            expression_blend,
            ExpressionBlend { from: MascotExpression::Smiling, to: MascotExpression::Worried, progress: 0.5 }
        );
    }

    #[test]
    fn taking_the_same_expression_again_does_not_restart_the_fade() {
        // Setup SUT
        let mut expression_fade = ExpressionFade::new();
        expression_fade.aim(MascotExpression::Neutral, 10.0);

        // Exercise
        expression_fade.aim(MascotExpression::Neutral, 10.2);

        // Verify
        assert!(!expression_fade.fading(10.0 + CROSS_FADE));
    }

    #[test]
    fn a_new_expression_taken_early_in_a_fade_fades_from_the_old_one() {
        // Setup SUT
        let mut expression_fade = ExpressionFade::new();
        expression_fade.aim(MascotExpression::Worried, 10.0);

        // Exercise
        expression_fade.aim(MascotExpression::Neutral, 10.0 + CROSS_FADE / 4.0);

        // Verify
        assert_eq!(expression_fade.blend(10.0 + CROSS_FADE / 4.0).from, MascotExpression::Smiling);
    }

    #[test]
    fn resetting_shows_the_smiling_expression_at_once() {
        // Setup SUT
        let mut expression_fade = ExpressionFade::new();
        expression_fade.aim(MascotExpression::Worried, 10.0);

        // Exercise
        expression_fade.reset();

        // Verify
        assert_eq!(
            expression_fade.blend(10.0 + CROSS_FADE / 2.0),
            ExpressionBlend { from: MascotExpression::Smiling, to: MascotExpression::Smiling, progress: 1.0 }
        );
    }
}
