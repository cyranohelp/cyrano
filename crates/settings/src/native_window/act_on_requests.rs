use std::sync::mpsc::Receiver;
use std::thread;

use eframe::egui::{Context, ViewportCommand, ViewportId};

use crate::SettingsWindowRequest;

/// Does what each of `settings_window_requests` asks of the window, on a
/// thread of its own, until they disconnect: brings it to the front,
/// unhidden, unminimised and focused, or closes it.
pub(crate) fn act_on_requests(egui_context: Context, settings_window_requests: Receiver<SettingsWindowRequest>) {
    thread::spawn(move || {
        for settings_window_request in settings_window_requests {
            match settings_window_request {
                SettingsWindowRequest::BringToFront => bring_to_front(&egui_context),
                SettingsWindowRequest::Close => send_close_command(&egui_context),
            }
        }
    });
}

/// Unhides and activates this process through AppKit, then sends the
/// window's commands, on the main thread and waiting for it, so that requests
/// stay in order. Winit focuses only a visible window, and a window hidden
/// with the application, as Command-H hides it, is not.
#[cfg(target_os = "macos")]
fn bring_to_front(egui_context: &Context) {
    use objc2_app_kit::NSApplication;

    dispatch2::run_on_main(|main_thread_marker| {
        let application = NSApplication::sharedApplication(main_thread_marker);
        application.unhide(None);
        application.activate();
        send_bring_to_front_commands(egui_context);
    });
}

/// Sends the window's commands, each of which asks an X11 window manager to
/// activate the window.
#[cfg(not(target_os = "macos"))]
fn bring_to_front(egui_context: &Context) {
    send_bring_to_front_commands(egui_context);
}

/// Asks egui to unminimise the window and focus it, and only then for a
/// frame, which carries out both: `send_viewport_cmd_to` asks for the frame
/// before it queues its command, and from another thread a frame may come in
/// between and leave the command waiting for the next one.
fn send_bring_to_front_commands(egui_context: &Context) {
    egui_context.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
    egui_context.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
    egui_context.request_repaint_of(ViewportId::ROOT);
}

/// Asks egui to close the window, and for the frame that carries it out.
fn send_close_command(egui_context: &Context) {
    egui_context.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
    egui_context.request_repaint_of(ViewportId::ROOT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::RawInput;

    #[test]
    fn bringing_the_window_to_the_front_unminimises_and_focuses_it() {
        // Setup SUT
        let egui_context = Context::default();
        egui_context.run_ui(RawInput::default(), |_| {}).drop_without_applying_deltas();

        // Exercise
        send_bring_to_front_commands(&egui_context);

        // Verify
        let mut full_output = egui_context.run_ui(RawInput::default(), |_| {});
        full_output.textures_delta.clear();
        assert_eq!(
            full_output.viewport_output[&ViewportId::ROOT].commands,
            vec![ViewportCommand::Minimized(false), ViewportCommand::Focus]
        );
    }

    #[test]
    fn closing_the_window_sends_it_the_close_command() {
        // Setup SUT
        let egui_context = Context::default();
        egui_context.run_ui(RawInput::default(), |_| {}).drop_without_applying_deltas();

        // Exercise
        send_close_command(&egui_context);

        // Verify
        let mut full_output = egui_context.run_ui(RawInput::default(), |_| {});
        full_output.textures_delta.clear();
        assert_eq!(full_output.viewport_output[&ViewportId::ROOT].commands, vec![ViewportCommand::Close]);
    }
}
