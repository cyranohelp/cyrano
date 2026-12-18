use std::sync::Arc;

use cyrano_ai_support_session::Command;
use cyrano_theme::{INK, Typeface};
use eframe::egui::epaint::RectShape;
use eframe::egui::layers::ShapeIdx;
use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Color32, Context, CornerRadius, CursorIcon, FontId, Galley, Id, Painter, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, pos2, vec2,
};

use crate::panel::panel_button::PanelButton;
use crate::panel::tail_shapes::tail_shapes;
use crate::placement::TailSide;
use crate::text::UserInterfaceText;
use crate::theme::{BORDER_WIDTH, BUTTON_HEIGHT, PANEL_RADIUS};

/// Where the panel draws itself in its window: its box, with the height the
/// window has now, its tail, and the band of its pills when it has any.
#[derive(Clone, Copy)]
pub(crate) struct PanelGeometry {
    pub(crate) panel_box: Rect,
    pub(crate) tail_rect: Rect,
    pub(crate) tail_side: TailSide,
    pub(crate) pills_band: Option<Rect>,
    /// How tall the box may grow, border included, on the screen it is on.
    pub(crate) tallest_box_height: f32,
}

/// Lays out a panel from top to bottom inside the canvas's yellow-bordered
/// box, and collects the command of the button that was clicked.
pub(crate) struct PanelPainter<'a> {
    ui: &'a mut Ui,
    /// Draws the box and the tail, outside the content's clip.
    frame_painter: Painter,
    background: ShapeIdx,
    tail_fill: ShapeIdx,
    tail_outline: ShapeIdx,
    panel_geometry: PanelGeometry,
    padding: f32,
    /// The border's colour and the tail's outline's, which a caution sets.
    accent: Color32,
    tail_colour: Color32,
    minimum_height: f32,
    y: f32,
    command: Option<Command>,
    user_interface_text: &'static UserInterfaceText,
}

/// What a painted panel needs from its window.
pub(crate) struct PanelOutput {
    /// The height the content needs, border included.
    pub(crate) height: f32,
    pub(crate) command: Option<Command>,
}

impl<'a> PanelPainter<'a> {
    pub(crate) fn begin(
        ui: &'a mut Ui,
        panel_geometry: PanelGeometry,
        padding: f32,
        accent: Color32,
        user_interface_text: &'static UserInterfaceText,
    ) -> PanelPainter<'a> {
        let frame_painter = ui.painter().clone();
        let background = frame_painter.add(Shape::Noop);
        let tail_fill = frame_painter.add(Shape::Noop);
        let tail_outline = frame_painter.add(Shape::Noop);
        // While the box grows towards the content's height, the content
        // stays inside it.
        ui.shrink_clip_rect(panel_geometry.panel_box.shrink(BORDER_WIDTH));
        let y = panel_geometry.panel_box.min.y + BORDER_WIDTH + padding;
        PanelPainter {
            ui,
            frame_painter,
            background,
            tail_fill,
            tail_outline,
            panel_geometry,
            padding,
            accent,
            tail_colour: INK,
            minimum_height: 0.0,
            y,
            command: None,
            user_interface_text,
        }
    }

    /// Keeps the box at least `height` points tall, border included.
    pub(crate) fn keep_height(&mut self, height: f32) {
        self.minimum_height = height;
    }

    pub(crate) fn left(&self) -> f32 {
        self.panel_geometry.panel_box.min.x + BORDER_WIDTH + self.padding
    }

    pub(crate) fn content_width(&self) -> f32 {
        self.panel_geometry.panel_box.width() - 2.0 * (BORDER_WIDTH + self.padding)
    }

    /// The box, with the height its window has now.
    pub(crate) fn panel_box(&self) -> Rect {
        self.panel_geometry.panel_box
    }

    /// Fills the tail with `fill` when it stands out of the box's top, as a
    /// band across the top does.
    pub(crate) fn fill_tail_at_top(&mut self, fill: Color32) {
        if self.panel_geometry.tail_side == TailSide::Top {
            self.tail_colour = fill;
        }
    }

    pub(crate) fn top(&self) -> f32 {
        self.y
    }

    /// Where the content ends in the tallest box the screen allows.
    pub(crate) fn tallest_bottom(&self) -> f32 {
        self.panel_geometry.panel_box.min.y + self.panel_geometry.tallest_box_height - BORDER_WIDTH - self.padding
    }

    /// Where the content ends in the box as tall as it is now, which is
    /// above where the content needs it to end while the box still grows.
    pub(crate) fn bottom(&self) -> f32 {
        self.panel_geometry.panel_box.max.y - BORDER_WIDTH - self.padding
    }

    /// Goes on from `top`, for content that is not placed right under what
    /// was painted last.
    pub(crate) fn move_to(&mut self, top: f32) {
        self.y = top;
    }

    /// The text of the panel's language.
    pub(crate) fn user_interface_text(&self) -> &'static UserInterfaceText {
        self.user_interface_text
    }

    pub(crate) fn painter(&self) -> &Painter {
        self.ui.painter()
    }

    pub(crate) fn context(&self) -> &Context {
        self.ui.ctx()
    }

    pub(crate) fn gap(&mut self, gap: f32) {
        self.y += gap;
    }

    /// Reserves `height` points of the column, for content painted by hand.
    pub(crate) fn advance(&mut self, height: f32) {
        self.y += height;
    }

    /// Moves down so that `rest_height` points of content end at the bottom
    /// of a box `panel_height` points tall, border included, as the canvas
    /// spreads a panel's content between its top and its bottom.
    pub(crate) fn gap_to_bottom(&mut self, panel_height: f32, rest_height: f32) {
        let rest_top = self.panel_geometry.panel_box.min.y + panel_height - BORDER_WIDTH - self.padding - rest_height;
        self.y = self.y.max(rest_top);
    }

    /// `text` wrapped at `wrap_width`, in the type scale's line height for
    /// its size.
    pub(crate) fn layout(&self, text: &str, font_id: FontId, colour: Color32, wrap_width: f32) -> Arc<Galley> {
        layout_panel_text(self.painter(), text, font_id, colour, wrap_width)
    }

    /// A paragraph across the whole content width.
    pub(crate) fn text(&mut self, text: &str, font_id: FontId, colour: Color32) {
        let galley = self.layout(text, font_id, colour, self.content_width());
        let height = galley.size().y;
        self.painter().galley(pos2(self.left(), self.y), galley, colour);
        self.y += height;
    }

    /// What a click on `rect` does, which the panel's own widgets, such as
    /// the indication's paging button, make clickable.
    pub(crate) fn interact(&self, rect: Rect, id: Id) -> Response {
        self.ui.interact(rect, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand)
    }

    /// Sends `command` when the panel finishes, as a clicked button does.
    pub(crate) fn send(&mut self, command: Command) {
        self.command = Some(command);
    }

    /// The panel's button, across the whole content width.
    pub(crate) fn button(&mut self, button: PanelButton) {
        let rect = Rect::from_min_size(pos2(self.left(), self.y), vec2(self.content_width(), BUTTON_HEIGHT));
        if button.paint(self.ui, rect).clicked() {
            self.command = Some(button.command);
        }
        self.y += BUTTON_HEIGHT;
    }

    /// Paints the box and its tail behind everything, and returns the height
    /// the content needs.
    pub(crate) fn finish(self) -> PanelOutput {
        let panel_geometry = &self.panel_geometry;
        let height = (self.y + self.padding + BORDER_WIDTH - panel_geometry.panel_box.min.y).max(self.minimum_height);
        let background = RectShape::new(
            panel_geometry.panel_box,
            CornerRadius::same(PANEL_RADIUS),
            INK,
            Stroke::new(BORDER_WIDTH, self.accent),
            StrokeKind::Inside,
        );
        self.frame_painter.set(self.background, background);
        let (tail_fill, tail_outline) =
            tail_shapes(panel_geometry.tail_rect, panel_geometry.tail_side, self.tail_colour, self.accent);
        self.frame_painter.set(self.tail_fill, tail_fill);
        self.frame_painter.set(self.tail_outline, tail_outline);
        PanelOutput { height, command: self.command }
    }
}

/// `text` wrapped at `wrap_width`, in the type scale's line height for its
/// size, as the panel lays it out: also before the panel is painted, to know
/// its height.
pub(crate) fn layout_panel_text(
    painter: &Painter,
    text: &str,
    font_id: FontId,
    colour: Color32,
    wrap_width: f32,
) -> Arc<Galley> {
    painter.layout_job(panel_layout_job(text, font_id, colour, wrap_width))
}

/// The layout of [`layout_panel_text`], for a caller that limits its lines.
pub(crate) fn panel_layout_job(text: &str, font_id: FontId, colour: Color32, wrap_width: f32) -> LayoutJob {
    let line_height = Typeface::line_height(font_id.size);
    let mut layout_job = LayoutJob::simple(text.to_string(), font_id, colour, wrap_width);
    for section in &mut layout_job.sections {
        section.format.line_height = Some(line_height);
    }
    layout_job
}
