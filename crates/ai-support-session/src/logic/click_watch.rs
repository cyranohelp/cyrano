use crate::logic::Context;
use crate::logic::click::Click;
use crate::{PixelRect, PointerSnapshot};

/// Sees clicks of any button in polled pointer snapshots: a press followed by
/// a release.
#[derive(Default)]
pub(crate) struct ClickWatch {
    /// `None` until the first snapshot, so that a button already held down is
    /// not taken for a press.
    button_was_down: Option<bool>,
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
        match (button_was_down, button_down) {
            (Some(false), true) => {
                let press_position = pointer_snapshot.position;
                self.pending_click = (!panel_area.is_some_and(|panel_area| panel_area.contains(press_position)))
                    .then_some(Click { press_position, by_primary_button: pointer_snapshot.primary_button_down });
                None
            }
            (Some(true), false) => self.pending_click.take(),
            (None, _) | (Some(false), false) | (Some(true), true) => None,
        }
    }
}
