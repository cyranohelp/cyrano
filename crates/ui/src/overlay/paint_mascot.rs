use eframe::egui::{Painter, Rect};

use crate::overlay::mascot_images::MascotImages;
use crate::overlay::paint_blinking_eye::paint_blinking_eye;
use crate::overlay::paint_eye_glow::paint_eye_glow;
use crate::placement::Staging;

/// The mascot as `staging` places him on `screen`, at `opacity`, with the
/// expression his images show at `time`. While the
/// desktop app looks at the screen, `glow` above 0, his eye blinks and casts its
/// light under him, as strongly as `glow` says.
pub(crate) fn paint_mascot(
    painter: &Painter,
    mascot_images: &MascotImages,
    screen: Rect,
    staging: &Staging,
    opacity: f32,
    glow: f32,
    time: f64,
) {
    let mascot_pose = &staging.mascot_pose;
    let eye = mascot_pose.eye();
    if glow > 0.0 {
        paint_eye_glow(painter, screen, eye, glow * opacity, time);
    }
    mascot_images.paint(painter, mascot_pose, opacity, time);
    if glow > 0.0 {
        paint_blinking_eye(painter, eye, glow * opacity, time);
    }
}
