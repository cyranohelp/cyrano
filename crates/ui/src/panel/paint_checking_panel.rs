use cyrano_theme::TEXT;
use eframe::egui::{Align2, Rect, pos2, vec2};

use crate::panel::paint_rotating_line::paint_rotating_line;
use crate::panel::panel_painter::PanelPainter;
use crate::theme::{TEXT_SIZE, TITLE_SIZE};
use cyrano_theme::Typeface;

const CHECKING_PANEL_HEIGHT: f32 = 160.0;
const LINE_HEIGHT: f32 = 32.0;

/// After a step: "Ricontrollo lo schermo…" and, at the bottom, a line that
/// changes every few seconds, or, once the user `told_to_wait`, clicking
/// meanwhile, that tells them to wait.
pub(crate) fn paint_checking_panel(panel_painter: &mut PanelPainter<'_>, told_to_wait: bool, time: f64) {
    panel_painter.keep_height(CHECKING_PANEL_HEIGHT);
    let user_interface_text = panel_painter.user_interface_text();
    panel_painter.text(user_interface_text.checking_title, Typeface::bold(TITLE_SIZE), TEXT);
    panel_painter.gap_to_bottom(CHECKING_PANEL_HEIGHT, LINE_HEIGHT);
    let line_rect = Rect::from_min_size(
        pos2(panel_painter.left(), panel_painter.top()),
        vec2(panel_painter.content_width(), LINE_HEIGHT),
    );
    paint_rotating_line(
        panel_painter.painter(),
        line_rect,
        Align2::LEFT_CENTER,
        if told_to_wait {
            std::slice::from_ref(&user_interface_text.still_looking)
        } else {
            user_interface_text.checking_lines
        },
        TEXT_SIZE,
        time,
    );
    panel_painter.advance(LINE_HEIGHT);
}
