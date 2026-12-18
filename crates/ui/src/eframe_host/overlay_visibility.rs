use eframe::egui::{Context, ViewportCommand};

/// Whether eframe takes the overlay for hidden.
#[derive(Default)]
pub(crate) struct OverlayVisibility {
    /// Whether eframe took the overlay for hidden at the last logic pass.
    overlay_hidden: bool,
}

impl OverlayVisibility {
    /// eframe skips the frames of a window that it takes for hidden, minimized
    /// or occluded, and the panel then never shows. The overlay lets clicks
    /// through and is mostly transparent, so a window manager may take it for
    /// covered by the window beneath, or minimize it with the others, as
    /// Xfwm4's "show desktop" can: the overlay is painted anyway while it
    /// `shows_anything`, and shown again if minimized. Only then: the request
    /// to paint asks for the next pass too, which would otherwise repaint the
    /// overlay without pause while the desktop app idles.
    pub(crate) fn keep_overlay_drawn(&mut self, context: &Context, shows_anything: bool) {
        let (minimized, occluded) = context.input(|input| (input.viewport().minimized, input.viewport().occluded));
        let overlay_hidden = minimized == Some(true) || occluded == Some(true);
        if overlay_hidden != self.overlay_hidden {
            eprintln!(
                "cyrano: the overlay is {}",
                if overlay_hidden {
                    format!("hidden (minimized: {minimized:?}, occluded: {occluded:?}): it is drawn anyway")
                } else {
                    "shown".to_string()
                }
            );
            self.overlay_hidden = overlay_hidden;
        }
        if minimized == Some(true) {
            context.send_viewport_cmd(ViewportCommand::Minimized(false));
        }
        if overlay_hidden && shows_anything {
            context.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        }
    }
}
