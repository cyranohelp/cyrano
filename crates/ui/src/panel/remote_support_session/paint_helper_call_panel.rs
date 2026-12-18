use std::sync::Arc;

use cyrano_ai_support_session::Helper;
use cyrano_theme::{Portrait, SECONDARY_TEXT, TEXT, Typeface, YELLOW};
use eframe::egui::{Galley, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::cubic_bezier_easing::CubicBezierEasing;
use crate::panel::panel_painter::{PanelPainter, layout_panel_text};
use crate::text::RemoteSupportSessionText;
use crate::theme::{BORDER_WIDTH, TEXT_SIZE};

/// The canvas pads a panel that starts with the helper's row 24 points
/// above, 4 less than below and at the sides.
const TOP_PADDING_REDUCTION: f32 = 4.0;
/// Between the helper's photo and the text beside it, here and in the
/// connected remote support session's panel.
pub(crate) const PORTRAIT_GAP: f32 = 16.0;
const ROW_GAP: f32 = 16.0;
/// The ring that pulses out of the caller's photo, as the canvas's
/// `call-ring 1.2s ease-out infinite` does: from 0.9 times the photo's size,
/// 90% opaque, to 1.35 times, transparent, over and over. It is drawn
/// behind the photo, which hides it until it grows past it.
const RING_PULSE: f64 = 1.2;
const RING_EASING: CubicBezierEasing = CubicBezierEasing { x1: 0.0, y1: 0.0, x2: 0.58, y2: 1.0 };
const RING_SCALES: (f32, f32) = (0.9, 1.35);
const RING_OPACITY: f32 = 0.9;
/// The ring's outline and its corners' radius at the photo's size, which
/// grow with it.
const RING_WIDTH: f32 = 3.0;
const RING_RADIUS: f32 = 16.0;
/// "Remote support", above the title.
const LABEL_SIZE: f32 = 17.0;
const TITLE_SIZE: f32 = 30.0;
/// Between "remote support" and the title.
const LABEL_GAP: f32 = 2.0;

/// The helper call's texts, laid out across its content's width: painting
/// the panel and knowing its height before it is painted share them.
struct HelperCallLayout {
    helper_row: HelperRow,
    hint_galley: Arc<Galley>,
}

impl HelperCallLayout {
    fn of(
        painter: &Painter,
        content_width: f32,
        helper: &Helper,
        remote_support_session_text: &RemoteSupportSessionText,
    ) -> HelperCallLayout {
        let name = &helper.name;
        let title = RemoteSupportSessionText::with_name(remote_support_session_text.helper_call_title_template, name);
        let helper_row = HelperRow::layout(painter, content_width, remote_support_session_text.remote_support, &title);
        let hint = RemoteSupportSessionText::with_name(remote_support_session_text.helper_call_hint_template, name);
        let hint_galley =
            layout_panel_text(painter, &hint, Typeface::regular(TEXT_SIZE), SECONDARY_TEXT, content_width);
        HelperCallLayout { helper_row, hint_galley }
    }

    /// From the content's top, moved up by `TOP_PADDING_REDUCTION`, to the
    /// end of the hint.
    fn content_height(&self) -> f32 {
        self.helper_row.height() + ROW_GAP + self.hint_galley.size().y
    }
}

/// The helper's photo, or initial, beside "remote support" over a bold
/// title, both centred in the row that the taller of the two fills: their
/// helper call while it rings. Painting the row and knowing its height
/// before it is painted share its layout.
struct HelperRow {
    label_galley: Arc<Galley>,
    title_galley: Arc<Galley>,
}

impl HelperRow {
    /// The row with `title`, laid out across a content `content_width` wide.
    fn layout(painter: &Painter, content_width: f32, label: &str, title: &str) -> HelperRow {
        let text_width = content_width - Portrait::WINDOW_SIZE - PORTRAIT_GAP;
        let label_galley = layout_panel_text(painter, label, Typeface::regular(LABEL_SIZE), SECONDARY_TEXT, text_width);
        let title_galley = layout_panel_text(painter, title, Typeface::bold(TITLE_SIZE), TEXT, text_width);
        HelperRow { label_galley, title_galley }
    }

    /// The label and the title, one above the other.
    fn column_height(&self) -> f32 {
        self.label_galley.size().y + LABEL_GAP + self.title_galley.size().y
    }

    fn height(&self) -> f32 {
        Portrait::WINDOW_SIZE.max(self.column_height())
    }

    /// Where the photo goes in the row whose top-left corner is at `left`
    /// and `top`.
    fn portrait_rect(&self, left: f32, top: f32) -> Rect {
        let row_centre_y = top + self.height() / 2.0;
        Rect::from_min_size(
            pos2(left, row_centre_y - Portrait::WINDOW_SIZE / 2.0),
            vec2(Portrait::WINDOW_SIZE, Portrait::WINDOW_SIZE),
        )
    }

    /// Paints the row of `helper` at the panel's top, and moves under it.
    fn paint(self, panel_painter: &mut PanelPainter<'_>, helper: &Helper) {
        let painter = panel_painter.painter().clone();
        let height = self.height();
        let portrait_rect = self.portrait_rect(panel_painter.left(), panel_painter.top());
        Portrait {
            name: &helper.name,
            photo: helper.photo.as_deref(),
            rect: portrait_rect,
            initial_size: Portrait::WINDOW_INITIAL_SIZE,
        }
        .paint(&painter);
        let text_left = portrait_rect.right() + PORTRAIT_GAP;
        let label_height = self.label_galley.size().y;
        let column_top = portrait_rect.center().y - self.column_height() / 2.0;
        painter.galley(pos2(text_left, column_top), self.label_galley, SECONDARY_TEXT);
        painter.galley(pos2(text_left, column_top + label_height + LABEL_GAP), self.title_galley, TEXT);
        panel_painter.advance(height);
    }
}

/// The height of the helper call's panel `width` wide, padded by
/// `padding`, border included, as painting it adds up.
pub(crate) fn helper_call_height(
    painter: &Painter,
    width: f32,
    padding: f32,
    helper: &Helper,
    remote_support_session_text: &RemoteSupportSessionText,
) -> f32 {
    let content_width = width - 2.0 * (BORDER_WIDTH + padding);
    let helper_call_layout = HelperCallLayout::of(painter, content_width, helper, remote_support_session_text);
    2.0 * (BORDER_WIDTH + padding) + helper_call_layout.content_height() - TOP_PADDING_REDUCTION
}

/// The helper call of `helper` while it rings: their photo, with a ring
/// pulsing out of it, beside "remote support" over who calls, and what
/// answering lets them do. Its buttons are its pills.
pub(crate) fn paint_helper_call_panel(panel_painter: &mut PanelPainter<'_>, helper: &Helper, time: f64) {
    let remote_support_session_text = panel_painter.user_interface_text().remote_support_session;
    let painter = panel_painter.painter().clone();
    let helper_call_layout =
        HelperCallLayout::of(&painter, panel_painter.content_width(), helper, remote_support_session_text);
    panel_painter.move_to(panel_painter.top() - TOP_PADDING_REDUCTION);
    let portrait_rect = helper_call_layout.helper_row.portrait_rect(panel_painter.left(), panel_painter.top());
    paint_ring(&painter, portrait_rect.center(), time);
    helper_call_layout.helper_row.paint(panel_painter, helper);
    panel_painter.gap(ROW_GAP);
    let hint_height = helper_call_layout.hint_galley.size().y;
    painter.galley(pos2(panel_painter.left(), panel_painter.top()), helper_call_layout.hint_galley, SECONDARY_TEXT);
    panel_painter.advance(hint_height);
}

/// The ring around the photo centred on `centre`, as large and as opaque as
/// it is at `time`.
fn paint_ring(painter: &Painter, centre: Pos2, time: f64) {
    let (scale, opacity) = ring_at(time);
    let ring_rect = Rect::from_center_size(centre, Vec2::splat(Portrait::WINDOW_SIZE * scale));
    painter.rect_stroke(
        ring_rect,
        RING_RADIUS * scale,
        Stroke::new(RING_WIDTH * scale, YELLOW.gamma_multiply(opacity)),
        StrokeKind::Inside,
    );
}

/// The ring's scale, of the photo's size, and its opacity at `time`.
fn ring_at(time: f64) -> (f32, f32) {
    let progress = ((time % RING_PULSE) / RING_PULSE) as f32;
    let eased = RING_EASING.ease(progress);
    let (smallest_scale, largest_scale) = RING_SCALES;
    (smallest_scale + (largest_scale - smallest_scale) * eased, RING_OPACITY * (1.0 - eased))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_starts_each_pulse_inside_the_photo_and_nearly_opaque() {
        // Exercise
        let (scale, opacity) = ring_at(2.0 * RING_PULSE);

        // Verify
        assert!((scale - 0.9).abs() < 1e-3 && (opacity - 0.9).abs() < 1e-3, "{scale} {opacity}");
    }

    #[test]
    fn the_ring_has_grown_past_the_photo_and_faded_halfway_through_a_pulse() {
        // Exercise
        let (scale, opacity) = ring_at(RING_PULSE / 2.0);

        // Verify
        assert!(scale > 1.125 && opacity < 0.45, "{scale} {opacity}");
    }
}
