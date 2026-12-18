use cyrano_ai_support_session::Command;
use cyrano_theme::{SECONDARY_TEXT, TEXT};
use eframe::egui::{Id, Rect, pos2, vec2};

use crate::panel::icon::Icon;
use crate::panel::loudness_history::LoudnessHistory;
use crate::panel::paint_transcript_quote::{TRANSCRIPT_LINE_HEIGHT, paint_transcript_quote};
use crate::panel::paint_voice_wave::paint_voice_wave;
use crate::panel::panel_button::{ButtonEmphasis, PanelButton};
use crate::panel::panel_painter::PanelPainter;
use crate::theme::{LISTENING_CONTROLS_HEIGHT, LISTENING_PANEL_HEIGHT, TEXT_SIZE, TITLE_SIZE};
use cyrano_theme::Typeface;

const WAVE_HEIGHT: f32 = 60.0;
/// A level this loud fills the wave: loud speech at a laptop's microphone.
/// Ordinary speech is a few hundredths, and reaches half the wave or more.
const LOUD_LEVEL: f32 = 0.1;
/// Between the transcript and the voice wave, as in the site's demo.
const TRANSCRIPT_GAP: f32 = 14.0;

/// "Come ti posso aiutare?", "Sono in ascolto" until the desktop app hears
/// something, and at the bottom what it hears, the voice wave and "Ho
/// finito". What it hears shows that it is listening, so the line that says
/// so leaves; its place stays empty, and nothing moves.
///
/// The first line of what it hears is where the box's own height puts it;
/// each further line makes the box taller, and moves the wave and the button
/// down.
///
/// The box takes a moment to grow. Meanwhile the wave and the button stay at
/// its bottom, as it is, and the new line shows as the box uncovers it:
/// placed under the new line at once, they would be cut off.
pub(crate) fn paint_listening_panel(panel_painter: &mut PanelPainter<'_>, levels: &[f32], transcript: &str, time: f64) {
    panel_painter.keep_height(LISTENING_PANEL_HEIGHT);
    let user_interface_text = panel_painter.user_interface_text();
    panel_painter.text(user_interface_text.listening_title, Typeface::bold(TITLE_SIZE), TEXT);
    panel_painter.gap(4.0);
    if transcript.is_empty() {
        panel_painter.text(user_interface_text.listening_hint, Typeface::regular(TEXT_SIZE), SECONDARY_TEXT);
    }
    panel_painter
        .gap_to_bottom(LISTENING_PANEL_HEIGHT, TRANSCRIPT_LINE_HEIGHT + TRANSCRIPT_GAP + LISTENING_CONTROLS_HEIGHT);
    let controls_top_in_box = panel_painter.bottom() - LISTENING_CONTROLS_HEIGHT;
    paint_transcript_quote(panel_painter, transcript, time, controls_top_in_box);
    panel_painter.gap(TRANSCRIPT_GAP);
    let needed_controls_top = panel_painter.top();
    panel_painter.move_to(needed_controls_top.min(controls_top_in_box));
    paint_wave(panel_painter, levels, time);
    panel_painter.gap(22.0);
    panel_painter.button(PanelButton {
        emphasis: ButtonEmphasis::Primary,
        label: user_interface_text.finished_speaking.to_string(),
        icon: Some(Icon::Check),
        icon_after_label: false,
        command: Command::FinishSpeaking,
    });
    // The height the box grows to.
    panel_painter.move_to(needed_controls_top + LISTENING_CONTROLS_HEIGHT);
}

/// The voice wave, which draws how loud the microphone was in the last
/// moments. The newest level is already the loudness of a tenth of a second,
/// so the wave follows it as it is.
fn paint_wave(panel_painter: &mut PanelPainter<'_>, levels: &[f32], time: f64) {
    let level = levels.last().copied().unwrap_or(0.0);
    let loudness = (level / LOUD_LEVEL).clamp(0.0, 1.0).sqrt();
    // The bars slide all the time: painted at every frame of the display,
    // they slide smoothly.
    panel_painter.context().request_repaint();
    let loudness_history = panel_painter.context().data_mut(|data| {
        let loudness_history =
            data.get_temp_mut_or_default::<LoudnessHistory>(Id::unique("voice_wave_loudness_history"));
        loudness_history.record(time, loudness);
        loudness_history.clone()
    });
    let rect = Rect::from_min_size(
        pos2(panel_painter.left(), panel_painter.top()),
        vec2(panel_painter.content_width(), WAVE_HEIGHT),
    );
    paint_voice_wave(panel_painter.painter(), rect, &loudness_history, time);
    panel_painter.advance(WAVE_HEIGHT);
}
