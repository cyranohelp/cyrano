use cyrano_theme::{SECONDARY_TEXT, TEXT, Typeface};
use std::sync::Arc;

use eframe::egui::{Color32, FontId, Galley, Painter, pos2};

use crate::panel::badge::Badge;
use crate::panel::panel_painter::{PanelPainter, panel_layout_job};
use crate::theme::{BADGE_DIAMETER, BADGE_GAP, TEXT_SIZE, TITLE_SIZE};

/// A title and, under it, its detail, after a badge when there is one, level
/// with its top, as in most panel headings.
pub(crate) struct Heading<'a> {
    pub(crate) badge: Option<Badge>,
    pub(crate) title: &'a str,
    pub(crate) detail: Option<&'a str>,
    /// Between the title and its detail.
    pub(crate) line_gap: f32,
    /// From the content's left edge to the heading's.
    pub(crate) inset: f32,
    /// At most this many lines of the title and of the detail, the rest
    /// elided, where the canvas limits them.
    pub(crate) max_lines: Option<(usize, usize)>,
}

/// The heading's title and detail, laid out beside its badge.
struct HeadingLayout {
    title_galley: Arc<Galley>,
    detail_galley: Option<Arc<Galley>>,
}

impl Heading<'_> {
    /// How wide the title and the detail are, beside the badge.
    pub(crate) fn text_width(&self, panel_painter: &PanelPainter<'_>) -> f32 {
        self.text_width_in(panel_painter.content_width())
    }

    /// How wide the title and the detail are, beside the badge, in content
    /// `content_width` wide.
    fn text_width_in(&self, content_width: f32) -> f32 {
        let badge_width = if self.badge.is_some() { BADGE_DIAMETER + BADGE_GAP } else { 0.0 };
        content_width - self.inset - badge_width
    }

    /// `text` laid out as the heading's title or detail, `font_id` says
    /// which, in at most `max_lines` lines.
    fn layout(
        &self,
        painter: &Painter,
        content_width: f32,
        text: &str,
        font_id: FontId,
        colour: Color32,
        max_lines: usize,
    ) -> Arc<Galley> {
        let mut layout_job = panel_layout_job(text, font_id, colour, self.text_width_in(content_width));
        layout_job.wrap.max_rows = max_lines;
        painter.layout_job(layout_job)
    }

    fn title_galley(&self, painter: &Painter, content_width: f32) -> Arc<Galley> {
        let title_max_lines = self.max_lines.map_or(usize::MAX, |(title_max_lines, _)| title_max_lines);
        self.layout(painter, content_width, self.title, Typeface::bold(TITLE_SIZE), TEXT, title_max_lines)
    }

    fn heading_layout(&self, painter: &Painter, content_width: f32) -> HeadingLayout {
        let detail_max_lines = self.max_lines.map_or(usize::MAX, |(_, detail_max_lines)| detail_max_lines);
        let title_galley = self.title_galley(painter, content_width);
        let detail_galley = self.detail.map(|detail| {
            let font_id = Typeface::regular(TEXT_SIZE);
            self.layout(painter, content_width, detail, font_id, SECONDARY_TEXT, detail_max_lines)
        });
        HeadingLayout { title_galley, detail_galley }
    }

    /// The height of the heading laid out as `heading_layout`, the badge's
    /// included.
    fn height_of(&self, heading_layout: &HeadingLayout) -> f32 {
        let title_height = heading_layout.title_galley.size().y;
        let text_height = match &heading_layout.detail_galley {
            Some(detail_galley) => title_height + self.line_gap + detail_galley.size().y,
            None => title_height,
        };
        let badge_height = if self.badge.is_some() { BADGE_DIAMETER } else { 0.0 };
        text_height.max(badge_height)
    }

    /// The title's height, which the room for the detail under it leaves out.
    pub(crate) fn title_height(&self, panel_painter: &PanelPainter<'_>) -> f32 {
        self.title_galley(panel_painter.painter(), panel_painter.content_width()).size().y
    }

    /// The height that painting the heading in content `content_width` wide
    /// takes, before it is painted.
    pub(crate) fn height(&self, painter: &Painter, content_width: f32) -> f32 {
        self.height_of(&self.heading_layout(painter, content_width))
    }

    pub(crate) fn paint(self, panel_painter: &mut PanelPainter<'_>) {
        let left = panel_painter.left() + self.inset;
        let badge_width = if self.badge.is_some() { BADGE_DIAMETER + BADGE_GAP } else { 0.0 };
        let text_left = left + badge_width;
        let heading_layout = self.heading_layout(panel_painter.painter(), panel_painter.content_width());
        let height = self.height_of(&heading_layout);
        let title_height = heading_layout.title_galley.size().y;
        let top = panel_painter.top();
        if let Some(badge) = self.badge {
            let badge_centre = pos2(left + BADGE_DIAMETER / 2.0, top + BADGE_DIAMETER / 2.0);
            badge.paint(panel_painter.painter(), badge_centre);
        }
        panel_painter.painter().galley(pos2(text_left, top), heading_layout.title_galley, TEXT);
        if let Some(detail_galley) = heading_layout.detail_galley {
            let detail_top = top + title_height + self.line_gap;
            panel_painter.painter().galley(pos2(text_left, detail_top), detail_galley, SECONDARY_TEXT);
        }
        panel_painter.advance(height);
    }
}
