use cyrano_theme::YELLOW;
use eframe::egui::{Context, Id, Painter, Pos2, Rect, pos2, vec2};

/// Each bar's share of the loudness, as the design system staggers their
/// heights, the same as the support app's voice meter.
const BAR_WEIGHTS: [f32; 4] = [0.45, 0.9, 0.65, 1.0];
const BAR_WIDTH: f32 = 4.0;
const BAR_GAP: f32 = 3.0;
const BAR_RADIUS: f32 = 2.0;
/// The tallest a bar grows, in a box `VOICE_METER_HEIGHT` tall.
const BAR_HEIGHT: f32 = 22.0;
pub(crate) const VOICE_METER_HEIGHT: f32 = 24.0;
pub(crate) const VOICE_METER_WIDTH: f32 = 4.0 * BAR_WIDTH + 3.0 * BAR_GAP;
/// How long a bar takes to follow the loudness, as the support app's bars
/// do, so that it rises and falls smoothly between two levels.
const BAR_EASING_SECONDS: f32 = 0.1;

/// The design system's voice meter, for the helper's voice: four yellow bars
/// side by side, from `left_centre`, each rising with `loudness`, from 0 for
/// silence to 1 for loud speech, at its own weight, and resting at a fifth of
/// its height.
pub(crate) fn paint_voice_meter(painter: &Painter, context: &Context, left_centre: Pos2, loudness: f32) {
    for (index, weight) in BAR_WEIGHTS.into_iter().enumerate() {
        let aimed_scale = 0.2 + 0.8 * (loudness * weight * 2.0).min(1.0);
        let scale =
            context.animate_value_with_time(Id::unique(("voice-meter-bar", index)), aimed_scale, BAR_EASING_SECONDS);
        let height = BAR_HEIGHT * scale;
        let left = left_centre.x + index as f32 * (BAR_WIDTH + BAR_GAP);
        let bar = Rect::from_min_size(pos2(left, left_centre.y - height / 2.0), vec2(BAR_WIDTH, height));
        painter.rect_filled(bar, BAR_RADIUS, YELLOW);
    }
}
