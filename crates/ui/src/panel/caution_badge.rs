use cyrano_ai_support_session::CautionLevel;
use cyrano_theme::{INK, RED, Typeface};
use eframe::egui::{CornerRadius, Rect, pos2};

use crate::panel::badge::Badge;
use crate::panel::icon::Icon;
use crate::panel::panel_painter::PanelPainter;
use crate::theme::{BAND_HEIGHT, BAND_LABEL_SIZE, BORDER_WIDTH, PANEL_RADIUS};

/// From the content's left edge to the band's icon, as to the heading's.
const BAND_INSET: f32 = 8.0;
const BAND_ICON_SIZE: f32 = 24.0;
const BAND_ICON_GAP: f32 = 10.0;

/// What shows a caution of `level` at the top of a panel: the badge before
/// the heading, a yellow "!" at the Confirm level and a red one at the Danger
/// level; at the Scam level, the red band "Likely scam" across the top of the
/// box, which it paints, in place of a badge.
pub(crate) fn caution_badge(panel_painter: &mut PanelPainter<'_>, level: CautionLevel) -> Option<Badge> {
    match level {
        CautionLevel::Confirm => Some(Badge::Icon(Icon::Exclamation)),
        CautionLevel::Danger => Some(Badge::DangerIcon(Icon::Exclamation)),
        CautionLevel::Scam => {
            paint_likely_scam_band(panel_painter);
            None
        }
    }
}

/// The red band across the top of the box, inside its border, with the
/// warning icon and "Likely scam" in ink; the content goes on under it, after
/// the panel's padding. The tail, when it stands out of the box's top, is red
/// too, so that the band flows into it.
fn paint_likely_scam_band(panel_painter: &mut PanelPainter<'_>) {
    let panel_box = panel_painter.panel_box();
    let band = Rect::from_min_max(
        pos2(panel_box.min.x + BORDER_WIDTH, panel_box.min.y + BORDER_WIDTH),
        pos2(panel_box.max.x - BORDER_WIDTH, panel_box.min.y + BORDER_WIDTH + BAND_HEIGHT),
    );
    let inner_radius = PANEL_RADIUS - BORDER_WIDTH as u8;
    let painter = panel_painter.painter();
    painter.rect_filled(band, CornerRadius { nw: inner_radius, ne: inner_radius, sw: 0, se: 0 }, RED);
    let icon_left = panel_painter.left() + BAND_INSET;
    Icon::Warning.paint(painter, pos2(icon_left + BAND_ICON_SIZE / 2.0, band.center().y), BAND_ICON_SIZE, INK);
    let label = panel_painter.user_interface_text().likely_scam;
    let label_galley = painter.layout_no_wrap(label.to_string(), Typeface::bold(BAND_LABEL_SIZE), INK);
    let label_top = band.center().y - label_galley.size().y / 2.0;
    painter.galley(pos2(icon_left + BAND_ICON_SIZE + BAND_ICON_GAP, label_top), label_galley, INK);
    panel_painter.fill_tail_at_top(RED);
    // Painted first, the content still starts the panel's padding under the
    // border.
    let padding = panel_painter.top() - (panel_box.min.y + BORDER_WIDTH);
    panel_painter.move_to(band.max.y + padding);
}
