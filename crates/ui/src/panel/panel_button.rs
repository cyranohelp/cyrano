use std::sync::Arc;

use cyrano_ai_support_session::Command;
use cyrano_theme::{INK, OUTLINE, RAISED, TEXT, YELLOW, YELLOW_HOVER};
use eframe::egui::text::{LayoutJob, TextWrapping};

use eframe::egui::{
    Color32, CornerRadius, CursorIcon, Galley, Id, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2,
};

use crate::panel::icon::Icon;
use crate::theme::{BUTTON_ICON_GAP, BUTTON_ICON_SIZE, BUTTON_LABEL_SIZE, BUTTON_RADIUS};
use cyrano_theme::Typeface;

/// A button inside the panel, the design system's L: the primary, solid
/// yellow with ink text, only for the one main answer to a question the panel
/// asks, such as "I'm done"; the secondary, outlined in grey, for an answer
/// that takes one click but should not be the obvious one, such as an
/// indication's second suggested action. The actions on the window itself
/// are its pills.
pub(crate) struct PanelButton {
    pub(crate) label: String,
    pub(crate) emphasis: ButtonEmphasis,
    pub(crate) icon: Option<Icon>,
    /// "Next" has its arrow after the label; other icons come before it.
    pub(crate) icon_after_label: bool,
    pub(crate) command: Command,
}

/// Whether a panel button is the primary or the secondary: also part of its
/// id, so that two suggested actions with the same label stay apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ButtonEmphasis {
    Primary,
    Secondary,
}

const SECONDARY_OUTLINE_WIDTH: f32 = 2.0;
/// From the button's sides to its label and icon, as the canvas pads them.
const BUTTON_PADDING: f32 = 28.0;

impl PanelButton {
    fn icon_width(&self) -> f32 {
        if self.icon.is_some() { BUTTON_ICON_SIZE + BUTTON_ICON_GAP } else { 0.0 }
    }

    /// The room for the label on a button `button_width` wide.
    fn label_room(&self, button_width: f32) -> f32 {
        button_width - 2.0 * BUTTON_PADDING - self.icon_width()
    }

    /// The label laid out on a button `button_width` wide, in `colour`. A
    /// label that the guidance model wrote may be too long for the button:
    /// it keeps to one line, cut short with "…".
    fn label_galley(&self, painter: &Painter, button_width: f32, colour: Color32) -> Arc<Galley> {
        let mut label_layout_job =
            LayoutJob::simple_singleline(self.label.clone(), Typeface::bold(BUTTON_LABEL_SIZE), colour);
        label_layout_job.wrap = TextWrapping {
            max_width: self.label_room(button_width),
            max_rows: 1,
            break_anywhere: false,
            overflow_character: Some('…'),
        };
        painter.layout_job(label_layout_job)
    }

    /// Paints the button in `rect` and returns its response.
    pub(crate) fn paint(&self, ui: &mut Ui, rect: Rect) -> Response {
        let response = ui
            .interact(rect, Id::unique(("panel-button", self.label.as_str(), self.emphasis)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let painter = ui.painter();
        let content_colour = match self.emphasis {
            ButtonEmphasis::Primary => {
                let fill = if response.hovered() { YELLOW_HOVER } else { YELLOW };
                painter.rect_filled(rect, CornerRadius::same(BUTTON_RADIUS), fill);
                INK
            }
            ButtonEmphasis::Secondary => {
                // Under the pointer, the raised fill, as every control that
                // reacts.
                let fill = if response.hovered() { RAISED } else { INK };
                let outline = Stroke::new(SECONDARY_OUTLINE_WIDTH, OUTLINE);
                painter.rect(rect, CornerRadius::same(BUTTON_RADIUS), fill, outline, StrokeKind::Inside);
                TEXT
            }
        };
        let label_galley = self.label_galley(painter, rect.width(), content_colour);
        let content_width = label_galley.size().x + self.icon_width();
        let mut x = rect.center().x - content_width / 2.0;
        let icon_centre_y = rect.center().y;
        if let Some(icon) = self.icon.filter(|_| !self.icon_after_label) {
            icon.paint(painter, pos2(x + BUTTON_ICON_SIZE / 2.0, icon_centre_y), BUTTON_ICON_SIZE, content_colour);
            x += self.icon_width();
        }
        let label_top = rect.center().y - label_galley.size().y / 2.0;
        let label_width = label_galley.size().x;
        painter.galley(pos2(x, label_top), label_galley, content_colour);
        if let Some(icon) = self.icon.filter(|_| self.icon_after_label) {
            let icon_x = x + label_width + BUTTON_ICON_GAP + BUTTON_ICON_SIZE / 2.0;
            icon.paint(painter, pos2(icon_x, icon_centre_y), BUTTON_ICON_SIZE, content_colour);
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, RawInput};

    use super::*;

    /// `panel_button`'s label laid out on a button `button_width` wide, with
    /// the user interface's typeface: its width, and its last character.
    fn laid_out_label(panel_button: &PanelButton, button_width: f32) -> (f32, char) {
        let context = Context::default();
        Typeface::install(&context);
        let mut laid_out_label = (0.0, ' ');
        context
            .run_ui(RawInput::default(), |ui| {
                let label_galley = panel_button.label_galley(ui.painter(), button_width, INK);
                let last_character =
                    label_galley.rows.last().and_then(|row| row.glyphs.last()).map_or(' ', |glyph| glyph.chr);
                laid_out_label = (label_galley.size().x, last_character);
            })
            .drop_without_applying_deltas();
        laid_out_label
    }

    #[test]
    fn a_label_too_long_for_its_button_is_cut_short_within_its_room() {
        // Setup SUT
        let panel_button = PanelButton {
            label: "Mostrami come segnalare questa email alla polizia postale".to_string(),
            emphasis: ButtonEmphasis::Secondary,
            icon: None,
            icon_after_label: false,
            command: Command::AcceptSuggestedAction { index: 1 },
        };

        // Exercise
        let (label_width, last_character) = laid_out_label(&panel_button, 474.0);

        // Verify
        assert!(label_width <= panel_button.label_room(474.0), "{label_width}");
        assert_eq!(last_character, '…');
    }

    #[test]
    fn a_label_that_fits_its_button_is_laid_out_whole() {
        // Setup SUT
        let panel_button = PanelButton {
            label: "Mostrami come eliminarla".to_string(),
            emphasis: ButtonEmphasis::Primary,
            icon: Some(Icon::ArrowRight),
            icon_after_label: true,
            command: Command::AcceptSuggestedAction { index: 0 },
        };

        // Exercise
        let (_, last_character) = laid_out_label(&panel_button, 474.0);

        // Verify
        assert_eq!(last_character, 'a');
    }

    #[test]
    fn the_label_room_leaves_out_the_padding_and_the_icon() {
        // Setup SUT
        let panel_button = PanelButton {
            label: "Mostrami come eliminarla".to_string(),
            emphasis: ButtonEmphasis::Primary,
            icon: Some(Icon::ArrowRight),
            icon_after_label: true,
            command: Command::AcceptSuggestedAction { index: 0 },
        };

        // Exercise and verify
        assert_eq!(panel_button.label_room(474.0), 474.0 - 2.0 * BUTTON_PADDING - BUTTON_ICON_SIZE - BUTTON_ICON_GAP);
    }
}
