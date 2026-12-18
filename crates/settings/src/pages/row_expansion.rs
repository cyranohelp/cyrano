use eframe::egui::emath::easing::cubic_out;
use eframe::egui::{Id, Ui};

/// How long, in seconds, a row takes to grow to show more under its top
/// line, or to shrink back: with an ease-out, both ways.
const EXPANSION_TIME: f64 = 0.25;

/// How far a row has grown toward showing more under its top line, which
/// its frames follow, from the time of each frame. Rows otherwise keep one
/// height in every state: the transition softens the exception, so that the
/// rows below move rather than jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowExpansion {
    expanded: bool,
    /// Its openness when `expanded` last changed, at `changed_at`.
    openness_at_change: f32,
    changed_at: f64,
}

impl RowExpansion {
    /// A row that has never been expanded. One first drawn expanded, as a
    /// helper's just added with their pairing code, grows from it too.
    const COLLAPSED: RowExpansion =
        RowExpansion { expanded: false, openness_at_change: 0.0, changed_at: f64::NEG_INFINITY };

    /// The openness of the row of `id` at this frame, from 0, collapsed, to
    /// 1, expanded, as it moves toward `expanded`. It asks for the next
    /// frame while it moves.
    pub(crate) fn openness_of(ui: &Ui, id: Id, expanded: bool) -> f32 {
        let now = ui.input(|input| input.time);
        let row_expansion =
            ui.data(|data| data.get_temp::<RowExpansion>(id)).unwrap_or(RowExpansion::COLLAPSED).toward(expanded, now);
        ui.data_mut(|data| data.insert_temp(id, row_expansion));
        if row_expansion.moving(now) {
            ui.ctx().request_repaint();
        }
        row_expansion.openness(now)
    }

    /// The expansion that moves toward `expanded` from `now`, from where it
    /// has got to.
    fn toward(self, expanded: bool, now: f64) -> RowExpansion {
        if expanded == self.expanded {
            return self;
        }
        RowExpansion { expanded, openness_at_change: self.openness(now), changed_at: now }
    }

    /// At `now`: from 0, collapsed, to 1, expanded, eased out.
    fn openness(self, now: f64) -> f32 {
        let target = if self.expanded { 1.0 } else { 0.0 };
        let progress = ((now - self.changed_at) / EXPANSION_TIME).clamp(0.0, 1.0) as f32;
        self.openness_at_change + (target - self.openness_at_change) * cubic_out(progress)
    }

    fn moving(self, now: f64) -> bool {
        now - self.changed_at < EXPANSION_TIME
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_that_starts_expanding_is_still_collapsed() {
        // Exercise
        let openness = RowExpansion::COLLAPSED.toward(true, 10.0).openness(10.0);

        // Verify
        assert_eq!(openness, 0.0);
    }

    #[test]
    fn a_row_is_fully_expanded_a_quarter_second_after_it_starts_expanding() {
        // Exercise
        let openness = RowExpansion::COLLAPSED.toward(true, 10.0).openness(10.25);

        // Verify
        assert_eq!(openness, 1.0);
    }

    #[test]
    fn a_row_expanding_has_covered_more_than_half_the_way_at_half_the_time() {
        // Exercise
        let openness = RowExpansion::COLLAPSED.toward(true, 10.0).openness(10.125);

        // Verify
        assert!(openness > 0.75, "{openness}");
    }

    #[test]
    fn a_row_collapsing_has_covered_more_than_half_the_way_at_half_the_time() {
        // Setup SUT
        let expanded = RowExpansion::COLLAPSED.toward(true, 10.0);

        // Exercise
        let openness = expanded.toward(false, 20.0).openness(20.125);

        // Verify
        assert!(openness < 0.25, "{openness}");
    }

    #[test]
    fn a_row_is_fully_collapsed_a_quarter_second_after_it_starts_collapsing() {
        // Setup SUT
        let expanded = RowExpansion::COLLAPSED.toward(true, 10.0);

        // Exercise
        let openness = expanded.toward(false, 20.0).openness(20.25);

        // Verify
        assert_eq!(openness, 0.0);
    }

    #[test]
    fn a_row_turned_back_while_expanding_collapses_from_where_it_had_got_to() {
        // Setup SUT
        let expanding = RowExpansion::COLLAPSED.toward(true, 10.0);
        let openness_when_turned = expanding.openness(10.1);

        // Exercise
        let openness = expanding.toward(false, 10.1).openness(10.1);

        // Verify
        assert_eq!(openness, openness_when_turned);
    }

    #[test]
    fn a_row_asked_to_stay_expanded_keeps_moving_from_when_it_started() {
        // Setup SUT
        let expanding = RowExpansion::COLLAPSED.toward(true, 10.0);

        // Exercise
        let still_expanding = expanding.toward(true, 10.1);

        // Verify
        assert_eq!(still_expanding, expanding);
    }

    #[test]
    fn a_row_stops_moving_a_quarter_second_after_it_starts() {
        // Exercise
        let moving = RowExpansion::COLLAPSED.toward(true, 10.0).moving(10.25);

        // Verify
        assert!(!moving);
    }
}
