use cyrano_theme::YELLOW;
use eframe::egui::{Painter, Rect, pos2, vec2};

use crate::panel::loudness_history::LoudnessHistory;

/// Thin bars close together, as a recorder draws a sound.
const BAR_WIDTH: f32 = 3.0;
const BAR_GAP: f32 = 3.0;
/// Barely rounded, so that a bar keeps its straight sides.
const BAR_RADIUS: f32 = 1.0;

/// A row of thin yellow bars across the whole width of `rect`, as wide as
/// the button under it, that shows how loud the microphone was in the last
/// seconds, as a recorder does. Each bar is one stretch of time, as tall as
/// it was loud then, up to the height of `rect`; a silent one is a dot. A bar
/// comes in at the right edge once its stretch is over, and slides to the
/// left as time passes, keeping its height: bars that stood still and changed
/// height instead would flicker.
///
/// The canvas's bars are few, thick and round, have heights of their own and
/// swing by themselves. These do none of it: a wave that moved in silence
/// would not show whether the desktop app hears anything.
pub(crate) fn paint_voice_wave(painter: &Painter, rect: Rect, loudness_history: &LoudnessHistory, time: f64) {
    let bar_pitch = BAR_WIDTH + BAR_GAP;
    // Two more than fit: the newest, which is still outside, and the one
    // that leaves at the left edge.
    let bars = (rect.width() / bar_pitch).ceil() as usize + 2;
    let pixels_per_point = painter.pixels_per_point();
    let painter = painter.with_clip_rect(rect);
    for (bars_ago, loudness) in loudness_history.bars(time, bars) {
        // The newest bar may still grow, so it waits outside the right edge
        // for its stretch to end.
        let left = rect.right() + bar_pitch - bars_ago * bar_pitch;
        // On whole pixels a bar looks the same wherever it is. Between them
        // its edges would blur more or less from frame to frame.
        let left = (left * pixels_per_point).round() / pixels_per_point;
        let height = (rect.height() * loudness).max(BAR_WIDTH);
        let bar = Rect::from_min_size(pos2(left, rect.center().y - height / 2.0), vec2(BAR_WIDTH, height));
        painter.rect_filled(bar, BAR_RADIUS, YELLOW);
    }
}
