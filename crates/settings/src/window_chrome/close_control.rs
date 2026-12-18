use eframe::egui::{Id, PointerButton, Role, Sense, Ui, ViewportCommand, WidgetInfo};

use crate::widgets::focus_ring;
use crate::window_chrome::close_control_look::CloseControlLook;
use crate::window_chrome::close_control_state::CloseControlState;

/// The control that closes a window without a title bar, drawn over what
/// lies in its corner as the system draws its own window controls: a click
/// closes the window. `label` names it for assistive technologies, which
/// find no other control: the greyed traffic lights are only painted.
pub(crate) fn close_control(ui: &mut Ui, label: &str) {
    show_close_control(ui, CloseControlLook::OF_SYSTEM, label);
}

/// The close control in `close_control_look`, which tests choose.
fn show_close_control(ui: &mut Ui, close_control_look: CloseControlLook, label: &str) {
    let window_rect = ui.ctx().content_rect();
    let close_rect = close_control_look.close_rect(window_rect);
    let hover_rect = close_control_look.hover_rect(window_rect);
    // The controls lie in an area that moves the window when dragged, which
    // egui marks dragged at the press. Under the close control, the greyed
    // lights and the gaps between them take the press and do nothing, as
    // macOS's own disabled lights do.
    ui.interact(hover_rect, Id::unique("window_controls"), Sense::CLICK | Sense::DRAG);
    // Sensing drags too, the close control takes the press from the area.
    let response = ui.interact(close_rect, Id::unique("close_control"), Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let pointer_on_control = response.contains_pointer();
    let close_control_state = CloseControlState::of(
        // Pressed by the primary button, and only while the pointer stays on
        // it, as the systems' own controls are: a release elsewhere closes
        // nothing.
        response.is_pointer_button_down_on() && ui.input(|input| input.pointer.primary_down()) && pointer_on_control,
        ui.rect_contains_pointer(hover_rect),
        ui.input(|input| input.focused),
    );
    close_control_look.paint(ui.painter(), window_rect, close_control_state);
    if response.has_focus() {
        focus_ring(ui.painter(), close_rect, close_control_look.corner_radius());
    }
    // egui takes a press held long, or moved a little, for a drag rather
    // than a click: released on the control, it closes all the same.
    if response.clicked() || (response.drag_stopped_by(PointerButton::Primary) && pointer_on_control) {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{
        Context, Event, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, ViewportCommand, ViewportId, pos2, vec2,
    };

    use super::show_close_control;
    use crate::window_chrome::close_control_look::CloseControlLook;
    use crate::window_chrome::window_drag_area::window_drag_area;

    /// Runs a frame for each of `frames`, the time in seconds and the
    /// events, in a window of `window_rect` that a drag area covers, with the
    /// close control in `close_control_look`, named `label`, over it.
    /// Returns the commands that the window received.
    fn run_frames(
        window_rect: Rect,
        close_control_look: CloseControlLook,
        label: &str,
        frames: Vec<(f64, Vec<Event>)>,
    ) -> Vec<ViewportCommand> {
        let context = Context::default();
        let mut viewport_commands = Vec::new();
        for (time, events) in frames {
            let raw_input =
                RawInput { screen_rect: Some(window_rect), time: Some(time), events, ..RawInput::default() };
            let mut full_output = context.run_ui(raw_input, |ui| {
                window_drag_area(ui, ui.max_rect(), Id::unique("drag_area"));
                show_close_control(ui, close_control_look, label);
            });
            full_output.textures_delta.clear();
            if let Some(viewport_output) = full_output.viewport_output.get(&ViewportId::ROOT) {
                viewport_commands.extend(viewport_output.commands.iter().cloned());
            }
        }
        viewport_commands
    }

    fn primary_button(position: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: position, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn a_click_on_the_close_control_over_a_drag_area_closes_the_window() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_centre = CloseControlLook::OF_SYSTEM.close_rect(window_rect).center();
        let viewport_commands = run_frames(
            window_rect,
            CloseControlLook::OF_SYSTEM,
            "Close",
            vec![
                (0.0, vec![Event::PointerMoved(close_centre)]),
                (0.1, vec![primary_button(close_centre, true)]),
                (0.2, vec![primary_button(close_centre, false)]),
                (0.3, Vec::new()),
            ],
        );

        // Verify
        assert!(viewport_commands.contains(&ViewportCommand::Close));
    }

    #[test]
    fn a_click_on_the_close_control_over_a_drag_area_does_not_move_the_window() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_centre = CloseControlLook::OF_SYSTEM.close_rect(window_rect).center();
        let viewport_commands = run_frames(
            window_rect,
            CloseControlLook::OF_SYSTEM,
            "Close",
            vec![
                (0.0, vec![Event::PointerMoved(close_centre)]),
                (0.1, vec![primary_button(close_centre, true)]),
                (0.2, vec![primary_button(close_centre, false)]),
                (0.3, Vec::new()),
            ],
        );

        // Verify
        assert!(!viewport_commands.contains(&ViewportCommand::StartDrag));
    }

    #[test]
    fn a_press_held_for_seconds_on_the_close_control_closes_the_window_when_released() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_centre = CloseControlLook::OF_SYSTEM.close_rect(window_rect).center();
        let viewport_commands = run_frames(
            window_rect,
            CloseControlLook::OF_SYSTEM,
            "Close",
            vec![
                (0.0, vec![Event::PointerMoved(close_centre)]),
                (0.1, vec![primary_button(close_centre, true)]),
                (1.5, Vec::new()),
                (2.0, vec![primary_button(close_centre, false)]),
                (2.1, Vec::new()),
            ],
        );

        // Verify
        assert!(viewport_commands.contains(&ViewportCommand::Close));
    }

    #[test]
    fn a_press_moved_across_the_close_control_closes_the_window_when_released_on_it() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_rect = CloseControlLook::OF_SYSTEM.close_rect(window_rect);
        let press_position = close_rect.left_center() + vec2(1.0, 0.0);
        let release_position = close_rect.right_center() - vec2(1.0, 0.0);
        let viewport_commands = run_frames(
            window_rect,
            CloseControlLook::OF_SYSTEM,
            "Close",
            vec![
                (0.0, vec![Event::PointerMoved(press_position)]),
                (0.1, vec![primary_button(press_position, true)]),
                (0.2, vec![Event::PointerMoved(release_position)]),
                (0.3, vec![primary_button(release_position, false)]),
                (0.4, Vec::new()),
            ],
        );

        // Verify
        assert!(viewport_commands.contains(&ViewportCommand::Close));
    }

    #[test]
    fn a_press_on_the_close_control_released_off_it_leaves_the_window_open() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let close_centre = CloseControlLook::OF_SYSTEM.close_rect(window_rect).center();
        let window_centre = window_rect.center();
        let viewport_commands = run_frames(
            window_rect,
            CloseControlLook::OF_SYSTEM,
            "Close",
            vec![
                (0.0, vec![Event::PointerMoved(close_centre)]),
                (0.1, vec![primary_button(close_centre, true)]),
                (0.2, vec![Event::PointerMoved(window_centre)]),
                (0.3, vec![primary_button(window_centre, false)]),
                (0.4, Vec::new()),
            ],
        );

        // Verify
        assert!(!viewport_commands.contains(&ViewportCommand::Close));
    }

    #[test]
    fn a_press_on_a_greyed_traffic_light_does_not_move_the_window() {
        // Exercise
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 700.0));
        let zoom_light_centre = CloseControlLook::Macos.hover_rect(window_rect).right_center() - vec2(6.0, 0.0);
        let viewport_commands = run_frames(
            window_rect,
            CloseControlLook::Macos,
            "Close",
            vec![
                (0.0, vec![Event::PointerMoved(zoom_light_centre)]),
                (0.1, vec![primary_button(zoom_light_centre, true)]),
                (0.2, vec![primary_button(zoom_light_centre, false)]),
                (0.3, Vec::new()),
            ],
        );

        // Verify
        assert!(!viewport_commands.contains(&ViewportCommand::StartDrag));
    }
}
