use eframe::egui::{Id, Rect, Sense, Ui, ViewportCommand};

/// Makes `rect` move the window when dragged, as a title bar would, from
/// where no other widget that takes clicks or drags is: a row, a button or a
/// field over it keeps its own press.
///
/// egui starts the drag of an area that senses only drags at the press, and
/// the window manager that then moves the window takes the pointer, and with
/// it the release: on X11 the click on a widget over the area was lost, and
/// had to be made twice. So the area senses drags only while the pointer is
/// over none of those widgets, which egui finds in the previous frame, as it
/// finds the press's widget; and it never starts a drag from over one, in
/// case the pointer reached it in the frame of the press.
pub(crate) fn window_drag_area(ui: &Ui, rect: Rect, id: Id) {
    let over_another_widget = interactive_widget_contains_pointer(ui, id);
    let sense = if over_another_widget { Sense::hover() } else { Sense::drag() };
    if ui.interact(rect, id, sense).drag_started() && !over_another_widget {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

/// Whether a widget other than the drag area of `drag_area_id`, that takes
/// clicks or drags, contains the pointer.
fn interactive_widget_contains_pointer(ui: &Ui, drag_area_id: Id) -> bool {
    let context = ui.ctx();
    let widgets_under_pointer = context.interaction_snapshot(|interaction| interaction.contains_pointer.clone());
    widgets_under_pointer
        .into_iter()
        .filter(|&widget_id| widget_id != drag_area_id)
        .filter_map(|widget_id| context.read_response(widget_id))
        .any(|response| response.sense.interactive())
}

#[cfg(test)]
mod tests {
    use eframe::egui::{
        Button, Context, Event, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, ViewportCommand, ViewportId, pos2,
        vec2,
    };

    use super::window_drag_area;

    /// Runs a frame for each of `frames`, the time in seconds and the
    /// events, in a window of `window_rect` that a drag area covers, with a
    /// button over it in `button_rect`. Returns the commands that the window
    /// received, and how many times the button was clicked.
    fn run_frames(
        window_rect: Rect,
        button_rect: Rect,
        frames: Vec<(f64, Vec<Event>)>,
    ) -> (Vec<ViewportCommand>, usize) {
        let context = Context::default();
        let mut viewport_commands = Vec::new();
        let mut button_clicks = 0;
        for (time, events) in frames {
            let raw_input =
                RawInput { screen_rect: Some(window_rect), time: Some(time), events, ..RawInput::default() };
            let mut full_output = context.run_ui(raw_input, |ui| {
                window_drag_area(ui, ui.max_rect(), Id::unique("drag_area"));
                if ui.put(button_rect, Button::new("Next")).clicked() {
                    button_clicks += 1;
                }
            });
            full_output.textures_delta.clear();
            if let Some(viewport_output) = full_output.viewport_output.get(&ViewportId::ROOT) {
                viewport_commands.extend(viewport_output.commands.iter().cloned());
            }
        }
        (viewport_commands, button_clicks)
    }

    fn primary_button(position: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: position, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn a_click_on_a_button_over_the_drag_area_clicks_it_at_once() {
        // Exercise
        let button_rect = Rect::from_min_size(pos2(100.0, 100.0), vec2(120.0, 40.0));
        let (_, button_clicks) = run_frames(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0)),
            button_rect,
            vec![
                (0.0, vec![Event::PointerMoved(button_rect.center())]),
                (0.1, vec![primary_button(button_rect.center(), true)]),
                (0.2, vec![primary_button(button_rect.center(), false)]),
                (0.3, Vec::new()),
            ],
        );

        // Verify
        assert_eq!(button_clicks, 1);
    }

    #[test]
    fn a_click_on_a_button_over_the_drag_area_does_not_move_the_window() {
        // Exercise
        let button_rect = Rect::from_min_size(pos2(100.0, 100.0), vec2(120.0, 40.0));
        let (viewport_commands, _) = run_frames(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0)),
            button_rect,
            vec![
                (0.0, vec![Event::PointerMoved(button_rect.center())]),
                (0.1, vec![primary_button(button_rect.center(), true)]),
                (0.2, vec![primary_button(button_rect.center(), false)]),
                (0.3, Vec::new()),
            ],
        );

        // Verify
        assert!(!viewport_commands.contains(&ViewportCommand::StartDrag));
    }

    #[test]
    fn a_press_on_a_button_reached_in_the_frame_of_the_press_does_not_move_the_window() {
        // Exercise
        let button_rect = Rect::from_min_size(pos2(100.0, 100.0), vec2(120.0, 40.0));
        let (viewport_commands, _) = run_frames(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0)),
            button_rect,
            vec![
                (0.0, vec![Event::PointerMoved(pos2(20.0, 20.0))]),
                (0.1, vec![Event::PointerMoved(button_rect.center()), primary_button(button_rect.center(), true)]),
                (0.2, vec![primary_button(button_rect.center(), false)]),
                (0.3, Vec::new()),
            ],
        );

        // Verify
        assert!(!viewport_commands.contains(&ViewportCommand::StartDrag));
    }

    #[test]
    fn a_press_beside_the_button_moves_the_window() {
        // Exercise
        let button_rect = Rect::from_min_size(pos2(100.0, 100.0), vec2(120.0, 40.0));
        let (viewport_commands, _) = run_frames(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0)),
            button_rect,
            vec![
                (0.0, vec![Event::PointerMoved(pos2(400.0, 300.0))]),
                (0.1, vec![primary_button(pos2(400.0, 300.0), true)]),
            ],
        );

        // Verify
        assert!(viewport_commands.contains(&ViewportCommand::StartDrag));
    }
}
