use cyrano_theme::SECONDARY_TEXT;
use eframe::egui::{Align2, Painter, Rect, vec2};

use cyrano_theme::Typeface;

/// Each line's turn, in seconds.
const TURN: f32 = 3.0;
/// The canvas's keyframes, as shares of the whole cycle: a line fades in by
/// the first, holds until the second, and has faded out by the third.
const FADED_IN: f32 = 0.05;
const FADING_OUT: f32 = 0.30;
const FADED_OUT: f32 = 0.35;
/// How far a line rises as it comes and goes.
const RISE: f32 = 6.0;

/// One of `lines` at a time, placed in `rect` by `align`, each for three
/// seconds: it rises into place as it fades in, and on as it fades out. A
/// single line stays.
pub(crate) fn paint_rotating_line(painter: &Painter, rect: Rect, align: Align2, lines: &[&str], size: f32, time: f64) {
    let anchor = align.pos_in_rect(&rect);
    if let [line] = lines {
        painter.text(anchor, align, *line, Typeface::regular(size), SECONDARY_TEXT);
        return;
    }
    let cycle = TURN * lines.len() as f32;
    // Wraps every hour, so that the seconds stay precise as f32.
    let time = (time % 3600.0) as f32;
    for (index, line) in lines.iter().enumerate() {
        let share = (time - index as f32 * TURN).rem_euclid(cycle) / cycle;
        let (opacity, offset) = if share < FADED_IN {
            let progress = share / FADED_IN;
            (progress, RISE * (1.0 - progress))
        } else if share < FADING_OUT {
            (1.0, 0.0)
        } else if share < FADED_OUT {
            let progress = (share - FADING_OUT) / (FADED_OUT - FADING_OUT);
            (1.0 - progress, -RISE * progress)
        } else {
            continue;
        };
        painter.text(
            anchor + vec2(0.0, offset),
            align,
            *line,
            Typeface::regular(size),
            SECONDARY_TEXT.gamma_multiply(opacity),
        );
    }
}
