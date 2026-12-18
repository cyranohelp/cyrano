use cyrano_ai_support_session::{CautionLevel, ClickStep, Command, ManualStep};

use crate::panel::badge::Badge;
use crate::panel::caution_badge::caution_badge;
use crate::panel::heading::Heading;
use crate::panel::icon::Icon;
use crate::panel::panel_button::{ButtonEmphasis, PanelButton};
use crate::panel::panel_painter::PanelPainter;

/// The heading's own inset, inside the panel's padding.
pub(crate) const HEADING_INSET: f32 = 4.0;

/// A click step, in the mascot's speech bubble: its number, or its caution's
/// badge, and its instruction; and "Next", as at a manual step, if it ends
/// with the next button, where the user's click cannot be seen.
pub(crate) fn paint_click_step_panel(
    panel_painter: &mut PanelPainter<'_>,
    number: u32,
    step: &ClickStep,
    ends_with_next_button: bool,
) {
    let badge = step_badge(panel_painter, number, step.recovery, step.caution_level);
    step_heading(panel_painter, badge, &step.instruction, step.detail.as_deref());
    if ends_with_next_button {
        next_button(panel_painter);
    }
}

/// A manual step: its number, or its caution's badge, its instruction and
/// "Next".
pub(crate) fn paint_manual_step_panel(panel_painter: &mut PanelPainter<'_>, number: u32, manual_step: &ManualStep) {
    let badge = step_badge(panel_painter, number, manual_step.recovery, manual_step.caution_level);
    step_heading(panel_painter, badge, &manual_step.instruction, manual_step.detail.as_deref());
    next_button(panel_painter);
}

/// "Next", under the step's heading, which says that the user has done it.
fn next_button(panel_painter: &mut PanelPainter<'_>) {
    panel_painter.gap(18.0);
    panel_painter.button(PanelButton {
        emphasis: ButtonEmphasis::Primary,
        label: panel_painter.user_interface_text().next.to_string(),
        icon: Some(Icon::ArrowRight),
        icon_after_label: true,
        command: Command::Next,
    });
}

/// A step's badge: its caution's in place of its number, when it has one.
fn step_badge(
    panel_painter: &mut PanelPainter<'_>,
    number: u32,
    recovery: bool,
    caution_level: Option<CautionLevel>,
) -> Option<Badge> {
    match caution_level {
        Some(caution_level) => caution_badge(panel_painter, caution_level),
        None => Some(Badge::for_step(number, recovery)),
    }
}

/// The badge, when there is one, beside the title and its detail, level with
/// the title's top.
fn step_heading(panel_painter: &mut PanelPainter<'_>, badge: Option<Badge>, title: &str, detail: Option<&str>) {
    panel_painter.gap(HEADING_INSET);
    Heading { badge, title, detail, line_gap: 6.0, inset: 2.0 * HEADING_INSET, max_lines: None }.paint(panel_painter);
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::Language;
    use cyrano_theme::{RED, Typeface, YELLOW};
    use eframe::egui::{Context, RawInput, Rect, pos2};

    use super::*;
    use crate::panel::panel_painter::PanelGeometry;
    use crate::placement::TailSide;
    use crate::text::UserInterfaceText;

    #[test]
    fn a_step_of_the_danger_level_shows_the_red_badge_in_place_of_its_number() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let panel_geometry = PanelGeometry {
            panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(520.0, 300.0)),
            tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
            tail_side: TailSide::Top,
            pills_band: None,
            tallest_box_height: 720.0,
        };

        // Exercise
        let mut badge = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let mut panel_painter =
                    PanelPainter::begin(ui, panel_geometry, 20.0, RED, UserInterfaceText::of(Language::Italian));
                badge = step_badge(&mut panel_painter, 3, false, Some(CautionLevel::Danger));
            })
            .drop_without_applying_deltas();

        // Verify
        assert_eq!(badge, Some(Badge::DangerIcon(Icon::Exclamation)));
    }

    #[test]
    fn a_step_of_the_confirm_level_shows_the_yellow_badge_in_place_of_its_number() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let panel_geometry = PanelGeometry {
            panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(520.0, 300.0)),
            tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
            tail_side: TailSide::Top,
            pills_band: None,
            tallest_box_height: 720.0,
        };

        // Exercise
        let mut badge = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let mut panel_painter =
                    PanelPainter::begin(ui, panel_geometry, 20.0, YELLOW, UserInterfaceText::of(Language::Italian));
                badge = step_badge(&mut panel_painter, 3, false, Some(CautionLevel::Confirm));
            })
            .drop_without_applying_deltas();

        // Verify
        assert_eq!(badge, Some(Badge::Icon(Icon::Exclamation)));
    }

    #[test]
    fn a_click_step_that_ends_with_the_next_button_is_as_tall_as_a_manual_step_of_the_same_text() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let panel_geometry = PanelGeometry {
            panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(380.0, 300.0)),
            tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
            tail_side: TailSide::Top,
            pills_band: None,
            tallest_box_height: 720.0,
        };
        let user_interface_text = UserInterfaceText::of(Language::Italian);

        // Exercise
        let click_step = ClickStep {
            instruction: "Clicca su «Scansiona»".to_string(),
            detail: Some("Lo scanner inizia a lavorare.".to_string()),
            target: cyrano_ai_support_session::PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        };
        let manual_step = ManualStep {
            instruction: "Clicca su «Scansiona»".to_string(),
            detail: Some("Lo scanner inizia a lavorare.".to_string()),
            recovery: false,
            completes_request: false,
            caution_level: None,
        };
        let mut heights = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let mut panel_painter = PanelPainter::begin(ui, panel_geometry, 20.0, YELLOW, user_interface_text);
                paint_click_step_panel(&mut panel_painter, 1, &click_step, true);
                let click_step_height = panel_painter.finish().height;
                let mut panel_painter = PanelPainter::begin(ui, panel_geometry, 20.0, YELLOW, user_interface_text);
                paint_manual_step_panel(&mut panel_painter, 1, &manual_step);
                heights = Some((click_step_height, panel_painter.finish().height));
            })
            .drop_without_applying_deltas();

        // Verify
        let (click_step_height, manual_step_height) = heights.unwrap();
        assert_eq!(click_step_height, manual_step_height);
    }

    #[test]
    fn a_click_step_without_the_next_button_is_shorter_than_the_same_step_with_it() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let panel_geometry = PanelGeometry {
            panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(380.0, 300.0)),
            tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
            tail_side: TailSide::Top,
            pills_band: None,
            tallest_box_height: 720.0,
        };
        let user_interface_text = UserInterfaceText::of(Language::Italian);

        // Exercise
        let click_step = ClickStep {
            instruction: "Clicca su «Scansiona»".to_string(),
            detail: Some("Lo scanner inizia a lavorare.".to_string()),
            target: cyrano_ai_support_session::PixelRect { x: 100.0, y: 100.0, width: 50.0, height: 20.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        };
        let mut heights = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let mut panel_painter = PanelPainter::begin(ui, panel_geometry, 20.0, YELLOW, user_interface_text);
                paint_click_step_panel(&mut panel_painter, 1, &click_step, false);
                let height_without_next_button = panel_painter.finish().height;
                let mut panel_painter = PanelPainter::begin(ui, panel_geometry, 20.0, YELLOW, user_interface_text);
                paint_click_step_panel(&mut panel_painter, 1, &click_step, true);
                heights = Some((height_without_next_button, panel_painter.finish().height));
            })
            .drop_without_applying_deltas();

        // Verify
        let (height_without_next_button, height_with_next_button) = heights.unwrap();
        assert!(height_without_next_button < height_with_next_button);
    }
}
