use cyrano_ai_support_session::Request;
use cyrano_theme::{SECONDARY_TEXT, TEXT, YELLOW};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{Align2, Rect, pos2, vec2};

use crate::panel::paint_rotating_line::paint_rotating_line;
use crate::panel::panel_painter::PanelPainter;
use crate::theme::{LISTENING_CONTROLS_HEIGHT, LISTENING_PANEL_HEIGHT, TEXT_SIZE, TITLE_SIZE};
use cyrano_theme::Typeface;

/// The line that changes, and the quote, are in the size of the listening
/// panel's "Sono in ascolto".
const TEXT_LINE_HEIGHT: f32 = 32.0;
const QUOTE_MARK_SIZE: f32 = 40.0;
const QUOTE_MARK_GAP: f32 = 8.0;
/// How far a quote mark's top is above its line's.
const QUOTE_MARK_RISE: f32 = 4.0;
/// The quote's lines beyond these end in "…".
const QUOTE_LINES: usize = 4;

/// "Controllo lo schermo…" and a line that changes every few seconds, and at
/// the bottom, where the listening panel has its wave and "I'm done", what
/// the user said between quote marks. Without a request, while the speech is
/// recognized, the quote is not there yet. Once the user `told_to_wait`,
/// clicking meanwhile, the line tells them to wait.
pub(crate) fn paint_looking_panel(
    panel_painter: &mut PanelPainter<'_>,
    request: Option<&Request>,
    told_to_wait: bool,
    time: f64,
) {
    panel_painter.keep_height(LISTENING_PANEL_HEIGHT);
    let user_interface_text = panel_painter.user_interface_text();
    panel_painter.text(user_interface_text.looking_title, Typeface::bold(TITLE_SIZE), TEXT);
    panel_painter.gap(4.0);
    let lines = if told_to_wait {
        std::slice::from_ref(&user_interface_text.still_looking)
    } else if request.is_some() {
        user_interface_text.looking_lines
    } else {
        std::slice::from_ref(&user_interface_text.transcribing)
    };
    paint_status_line(panel_painter, lines, time);
    panel_painter.gap_to_bottom(LISTENING_PANEL_HEIGHT, LISTENING_CONTROLS_HEIGHT);
    if let Some(request) = request {
        paint_quote(panel_painter, request.text());
    }
    panel_painter.advance(LISTENING_CONTROLS_HEIGHT);
}

fn paint_status_line(panel_painter: &mut PanelPainter<'_>, lines: &[&str], time: f64) {
    let rect = Rect::from_min_size(
        pos2(panel_painter.left(), panel_painter.top()),
        vec2(panel_painter.content_width(), TEXT_LINE_HEIGHT),
    );
    paint_rotating_line(panel_painter.painter(), rect, Align2::LEFT_CENTER, lines, TEXT_SIZE, time);
    panel_painter.advance(TEXT_LINE_HEIGHT);
}

/// The request in four lines at most, centred in the controls' height, with
/// the opening mark before its first line and the closing mark at the right
/// edge, level with its last line, so that it shows even when the text is cut.
fn paint_quote(panel_painter: &PanelPainter<'_>, text: &str) {
    let left = panel_painter.left();
    let width = panel_painter.content_width();
    let opening_mark = panel_painter.layout("“", Typeface::bold(QUOTE_MARK_SIZE), YELLOW, f32::INFINITY);
    let closing_mark = panel_painter.layout("”", Typeface::bold(QUOTE_MARK_SIZE), YELLOW, f32::INFINITY);
    let mark_width = opening_mark.size().x.max(closing_mark.size().x);
    let quote_width = width - 2.0 * (mark_width + QUOTE_MARK_GAP);
    let mut layout_job = LayoutJob::default();
    layout_job.append(
        text,
        0.0,
        TextFormat {
            font_id: Typeface::regular(TEXT_SIZE),
            color: SECONDARY_TEXT,
            line_height: Some(TEXT_LINE_HEIGHT),
            ..TextFormat::default()
        },
    );
    layout_job.wrap = TextWrapping {
        max_width: quote_width,
        max_rows: QUOTE_LINES,
        break_anywhere: false,
        overflow_character: Some('…'),
    };
    let quote_galley = panel_painter.painter().layout_job(layout_job);
    let quote_height = quote_galley.size().y;
    let quote_top = panel_painter.top() + (LISTENING_CONTROLS_HEIGHT - quote_height) / 2.0;
    let last_line_top = quote_top + quote_height - TEXT_LINE_HEIGHT;
    let closing_mark_left = left + width - closing_mark.size().x;
    let painter = panel_painter.painter();
    painter.galley(pos2(left, quote_top - QUOTE_MARK_RISE), opening_mark, YELLOW);
    painter.galley(pos2(left + mark_width + QUOTE_MARK_GAP, quote_top), quote_galley, SECONDARY_TEXT);
    painter.galley(pos2(closing_mark_left, last_line_top - QUOTE_MARK_RISE), closing_mark, YELLOW);
}
