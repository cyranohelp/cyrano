use crate::logic::Context;
use crate::logic::click::Click;
use crate::{PixelPoint, PixelRect, PointerSnapshot, PressCounts};

/// Sees clicks of any button in polled pointer snapshots: a press followed by
/// a release, or, where the snapshots have press counts, a press and its
/// release that both came between two snapshots.
#[derive(Default)]
pub(crate) struct ClickWatch {
    /// `None` until the first snapshot, so that a button already held down is
    /// not taken for a press.
    button_was_down: Option<bool>,
    /// The press counts of the last snapshot, if it had them.
    last_press_counts: Option<PressCounts>,
    /// The click that the button held down makes once released: none when
    /// it was pressed on the panel.
    pending_click: Option<Click>,
}

impl ClickWatch {
    /// Polls the pointer, and returns the click that the snapshot completes
    /// anywhere but on the panel. Without a pointer observer it sees none:
    /// each activity that watches then waits for the panel's controls
    /// instead, which the user interface shows.
    pub(crate) fn click_outside_panel(&mut self, context: &Context) -> Option<Click> {
        let pointer_observer = context.requirements.pointer_observer.as_ref()?;
        // A failed poll is skipped: the next one sees the click.
        let pointer_snapshot = pointer_observer.pointer().ok()?;
        self.observe(pointer_snapshot, context.panel_area)
    }

    /// Returns the click that `pointer_snapshot` completes, made by the button
    /// that went down at its press, unless it went down in `panel_area`. The
    /// panel is told apart at the press: a press on the panel is the panel's
    /// wherever the panel is at the release, as it may have moved or grown
    /// meanwhile.
    fn observe(&mut self, pointer_snapshot: PointerSnapshot, panel_area: Option<PixelRect>) -> Option<Click> {
        let button_down = pointer_snapshot.primary_button_down || pointer_snapshot.other_button_down;
        let button_was_down = self.button_was_down.replace(button_down);
        let last_press_counts = std::mem::replace(&mut self.last_press_counts, pointer_snapshot.press_counts);
        match (button_was_down, button_down) {
            (Some(false), true) => {
                self.pending_click =
                    click_outside(pointer_snapshot.position, pointer_snapshot.primary_button_down, panel_area);
                None
            }
            (Some(true), false) => self.pending_click.take(),
            // Neither snapshot saw a button down, but a press and its release
            // may have come between them: a quick tap on a trackpad, or a
            // press and release that a busy system delivered at once. The
            // click is taken where the pointer is now, which seldom moves
            // during a click.
            (Some(false), false) => {
                let (Some(last_press_counts), Some(press_counts)) = (last_press_counts, pointer_snapshot.press_counts)
                else {
                    return None;
                };
                let primary_pressed = press_counts.primary != last_press_counts.primary;
                let other_pressed = press_counts.other != last_press_counts.other;
                if !primary_pressed && !other_pressed {
                    return None;
                }
                click_outside(pointer_snapshot.position, primary_pressed, panel_area)
            }
            (None, _) | (Some(true), true) => None,
        }
    }
}

/// The click pressed at `press_position`, unless that is in `panel_area`.
fn click_outside(press_position: PixelPoint, by_primary_button: bool, panel_area: Option<PixelRect>) -> Option<Click> {
    (!panel_area.is_some_and(|panel_area| panel_area.contains(press_position)))
        .then_some(Click { press_position, by_primary_button })
}
