use std::collections::VecDeque;

/// How long the stretch of time of one bar of the voice wave is, in seconds.
/// The wave moves by one bar in it: slowly enough that the bars, which are
/// all alike in silence, are seen to slide, and do not seem to flicker in
/// place as they do when each frame moves them by much of their spacing.
const BAR_SECONDS: f64 = 0.1;
/// How many bars are kept: more than the voice wave shows across the panel.
const KEPT_BARS: usize = 120;
/// A loudness recorded this long after the one before it, in seconds, starts
/// a new listening: what was heard before is forgotten.
const NEW_LISTENING_SECONDS: f64 = 0.5;

/// How loud the microphone was in the last seconds, from 0 to 1, as the bars
/// that the voice wave draws: one for each stretch of time, with the loudest
/// heard in it. A bar changes only while its stretch lasts, so the wave can
/// move its bars along without changing them. The panel keeps it between
/// frames.
#[derive(Clone, Default)]
pub(crate) struct LoudnessHistory {
    /// The loudness of each bar, oldest first.
    loudnesses: VecDeque<f32>,
    /// Which stretch of time the newest bar is of, counted from time zero.
    newest_stretch: i64,
}

impl LoudnessHistory {
    /// Adds the loudness heard at `time`, in seconds.
    pub(crate) fn record(&mut self, time: f64, loudness: f32) {
        let stretch = (time / BAR_SECONDS).floor() as i64;
        let stretches_since_newest = stretch - self.newest_stretch;
        if stretches_since_newest as f64 * BAR_SECONDS > NEW_LISTENING_SECONDS {
            self.loudnesses.clear();
        }
        match self.loudnesses.back_mut() {
            Some(newest_loudness) if stretches_since_newest <= 0 => *newest_loudness = newest_loudness.max(loudness),
            // A stretch in which nothing was recorded takes the loudness
            // recorded next.
            Some(_newest_loudness) => self.loudnesses.extend((0..stretches_since_newest).map(|_stretch| loudness)),
            None => self.loudnesses.push_back(loudness),
        }
        self.newest_stretch = stretch;
        while self.loudnesses.len() > KEPT_BARS {
            self.loudnesses.pop_front();
        }
    }

    /// The newest `count` bars at `time`, newest first: how many bars ago
    /// each one's stretch began, which grows evenly with time, and its
    /// loudness. Bars from before anything was recorded are silent.
    pub(crate) fn bars(&self, time: f64, count: usize) -> Vec<(f32, f32)> {
        let newest_bars_ago = (time / BAR_SECONDS - self.newest_stretch as f64) as f32;
        let silence = std::iter::repeat(0.0);
        self.loudnesses
            .iter()
            .rev()
            .copied()
            .chain(silence)
            .take(count)
            .enumerate()
            .map(|(bars_before_newest, loudness)| (newest_bars_ago + bars_before_newest as f32, loudness))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_keeps_the_loudest_heard_in_its_stretch_of_time() {
        // Setup SUT
        let mut loudness_history = LoudnessHistory::default();
        loudness_history.record(10.01, 0.2);
        loudness_history.record(10.02, 0.6);

        // Exercise
        loudness_history.record(10.04, 0.3);

        // Verify
        let loudnesses: Vec<f32> =
            loudness_history.bars(10.04, 1).into_iter().map(|(_bars_ago, loudness)| loudness).collect();
        assert_eq!(loudnesses, vec![0.6]);
    }

    #[test]
    fn a_new_stretch_of_time_adds_a_bar_and_leaves_the_one_before_as_it_was() {
        // Setup SUT
        let mut loudness_history = LoudnessHistory::default();
        loudness_history.record(10.01, 0.2);

        // Exercise
        loudness_history.record(10.11, 0.6);

        // Verify
        let loudnesses: Vec<f32> =
            loudness_history.bars(10.11, 2).into_iter().map(|(_bars_ago, loudness)| loudness).collect();
        assert_eq!(loudnesses, vec![0.6, 0.2]);
    }

    #[test]
    fn a_bar_is_further_back_as_time_passes() {
        // Setup SUT
        let mut loudness_history = LoudnessHistory::default();
        loudness_history.record(10.01, 0.2);

        // Exercise
        let bars = loudness_history.bars(10.22, 1);

        // Verify: 0.22 seconds after its stretch began, at 10.0.
        let (bars_ago, _loudness) = bars[0];
        assert!((bars_ago - 2.2).abs() < 0.001, "the bar was {bars_ago} bars ago");
    }

    #[test]
    fn bars_from_before_anything_was_recorded_are_silent() {
        // Setup SUT
        let mut loudness_history = LoudnessHistory::default();
        loudness_history.record(10.01, 0.8);

        // Exercise
        let bars = loudness_history.bars(10.01, 3);

        // Verify
        let loudnesses: Vec<f32> = bars.into_iter().map(|(_bars_ago, loudness)| loudness).collect();
        assert_eq!(loudnesses, vec![0.8, 0.0, 0.0]);
    }

    #[test]
    fn a_stretch_of_time_in_which_nothing_was_recorded_takes_the_loudness_recorded_next() {
        // Setup SUT
        let mut loudness_history = LoudnessHistory::default();
        loudness_history.record(10.01, 0.2);

        // Exercise
        loudness_history.record(10.21, 0.6);

        // Verify
        let loudnesses: Vec<f32> =
            loudness_history.bars(10.21, 3).into_iter().map(|(_bars_ago, loudness)| loudness).collect();
        assert_eq!(loudnesses, vec![0.6, 0.6, 0.2]);
    }

    #[test]
    fn a_loudness_recorded_after_a_pause_forgets_the_listening_before_it() {
        // Setup SUT
        let mut loudness_history = LoudnessHistory::default();
        loudness_history.record(10.01, 0.9);

        // Exercise
        loudness_history.record(12.01, 0.1);

        // Verify
        let loudnesses: Vec<f32> =
            loudness_history.bars(12.01, 2).into_iter().map(|(_bars_ago, loudness)| loudness).collect();
        assert_eq!(loudnesses, vec![0.1, 0.0]);
    }
}
