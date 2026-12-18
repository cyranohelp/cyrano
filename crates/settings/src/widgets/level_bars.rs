use cyrano_theme::{RAISED, YELLOW};
use eframe::egui::{CornerRadius, Rect, Sense, Ui, pos2, vec2};

const BAR_WIDTH: f32 = 5.0;
const BAR_GAP: f32 = 5.0;
const MIN_HEIGHT: f32 = 5.0;
const MAX_HEIGHT: f32 = 40.0;
/// Below this loudness a bar stays grey: the room, not a voice.
const VOICE_LEVEL: f32 = 0.08;

/// How wide `level_bars` draws `count` levels.
pub(crate) fn level_bars_width(count: usize) -> f32 {
    let count = count as f32;
    count * BAR_WIDTH + (count - 1.0).max(0.0) * BAR_GAP
}

/// The microphone's recent loudness, oldest first, as bars that rise with the
/// voice: grey and low in silence, yellow when it hears someone. Each level
/// is from 0 to 1.
pub(crate) fn level_bars(ui: &mut Ui, levels: &[f32]) {
    let size = vec2(level_bars_width(levels.len()), MAX_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    for (index, level) in levels.iter().enumerate() {
        let height = MIN_HEIGHT + (MAX_HEIGHT - MIN_HEIGHT) * level.clamp(0.0, 1.0);
        let left = rect.left() + index as f32 * (BAR_WIDTH + BAR_GAP);
        let bar = Rect::from_center_size(pos2(left + BAR_WIDTH / 2.0, rect.center().y), vec2(BAR_WIDTH, height));
        let colour = if *level >= VOICE_LEVEL { YELLOW } else { RAISED };
        painter.rect_filled(bar, CornerRadius::same(3), colour);
    }
}
