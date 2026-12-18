use cyrano_ai_support_session::{Command, Indication, SuggestedAction};
use cyrano_theme::Typeface;

use crate::panel::caution_badge::caution_badge;
use crate::panel::heading::Heading;
use crate::panel::icon::Icon;
use crate::panel::indication::IndicationPaging;
use crate::panel::indication::detail_pages::detail_pages;
use crate::panel::indication::paint_paging_row::paint_paging_row;
use crate::panel::panel_button::{ButtonEmphasis, PanelButton};
use crate::panel::panel_painter::PanelPainter;
use crate::panel::step_panels::HEADING_INSET;
use crate::theme::{BUTTON_HEIGHT, TEXT_SIZE};

/// From the heading to the button under it.
const BUTTON_GAP: f32 = 20.0;
/// Between two suggested actions' buttons.
const SUGGESTED_ACTIONS_GAP: f32 = 8.0;
/// An indication's title keeps to two lines, on every page.
pub(crate) const TITLE_LINES: usize = 2;
/// Between the title and the detail.
pub(crate) const LINE_GAP: f32 = 6.0;

/// An indication, in the mascot's speech bubble: where the thing is, or what
/// an area of the screen shows, with its caution's badge or band, and its
/// suggested actions, stacked across its width: the main one as the primary
/// button, and the second as the secondary. Each button cuts its own label
/// short if it is too long, so that both always show what the voice reads.
///
/// The box grows with the detail up to the tallest the screen allows; a
/// longer detail pages, the title on every page, with the paging row under
/// it, every page as tall as the tallest, so that the panel stays still as
/// its pages turn. The panel tells the AI support session which page it
/// shows, the only one of a short indication too, so that the voice reads
/// that page, through `indication_paging`, which the scene keeps.
pub(crate) fn paint_indication_panel(
    panel_painter: &mut PanelPainter<'_>,
    indication: &Indication,
    indication_paging: &mut IndicationPaging,
) {
    let badge = indication.caution_level.and_then(|caution_level| caution_badge(panel_painter, caution_level));
    panel_painter.gap(HEADING_INSET);
    let buttons = suggested_action_buttons(&indication.suggested_actions);
    let buttons_height = suggested_action_buttons_height(buttons.len());
    let mut heading = Heading {
        badge,
        title: &indication.text,
        detail: None,
        line_gap: LINE_GAP,
        inset: 2.0 * HEADING_INSET,
        max_lines: Some((TITLE_LINES, usize::MAX)),
    };
    let heading_top = panel_painter.top();
    let title_height = heading.title_height(panel_painter);
    let detail_pages = indication.detail.as_deref().map(|detail| {
        let room = panel_painter.tallest_bottom() - heading_top - title_height - LINE_GAP - buttons_height;
        detail_pages(panel_painter.painter(), detail, heading.text_width(panel_painter), room)
    });
    let page_count = detail_pages.as_ref().map_or(1, |detail_pages| detail_pages.pages.len());
    // The pages change with the screen, which may change while the
    // indication shows.
    let page_index = indication_paging.page_index.min(page_count - 1);
    let detail_page = detail_pages.as_ref().map(|detail_pages| detail_pages.pages[page_index].clone());
    let show_page_command = Command::ShowIndicationPage { detail_page: detail_page.clone(), page_index, page_count };
    if indication_paging.told_page_command.as_ref() != Some(&show_page_command) {
        panel_painter.send(show_page_command);
    }
    heading.detail = detail_page.as_deref();
    heading.paint(panel_painter);
    if let Some(detail_pages) = detail_pages.filter(|detail_pages| detail_pages.pages.len() > 1) {
        let tallest_page_bottom =
            heading_top + title_height + LINE_GAP + detail_pages.page_lines as f32 * Typeface::line_height(TEXT_SIZE);
        panel_painter.move_to(panel_painter.top().max(tallest_page_bottom));
        if paint_paging_row(panel_painter, page_index, page_count) {
            indication_paging.page_index = (page_index + 1) % page_count;
            panel_painter.context().request_repaint();
        }
    }
    let mut buttons = buttons.into_iter();
    let Some(main_button) = buttons.next() else {
        return;
    };
    panel_painter.gap(BUTTON_GAP);
    panel_painter.button(main_button);
    for other_button in buttons {
        panel_painter.gap(SUGGESTED_ACTIONS_GAP);
        panel_painter.button(other_button);
    }
    panel_painter.gap(HEADING_INSET);
}

/// The height that `count` suggested actions' buttons take under the
/// detail, with the gaps around them.
pub(crate) fn suggested_action_buttons_height(count: usize) -> f32 {
    match count {
        0 => 0.0,
        count => BUTTON_GAP + count as f32 * BUTTON_HEIGHT + (count - 1) as f32 * SUGGESTED_ACTIONS_GAP + HEADING_INSET,
    }
}

/// The buttons of `suggested_actions`, from the top: the main one as the
/// primary button, with its arrow, and the second as the secondary.
fn suggested_action_buttons(suggested_actions: &[SuggestedAction]) -> Vec<PanelButton> {
    suggested_actions
        .iter()
        .enumerate()
        .map(|(index, suggested_action)| {
            let main = index == 0;
            PanelButton {
                emphasis: if main { ButtonEmphasis::Primary } else { ButtonEmphasis::Secondary },
                label: suggested_action.label.clone(),
                icon: main.then_some(Icon::ArrowRight),
                icon_after_label: main,
                command: Command::AcceptSuggestedAction { index },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{Language, PixelRect, Request};
    use cyrano_theme::YELLOW;
    use eframe::egui::{Context, RawInput, Rect, pos2};

    use super::*;
    use crate::panel::panel_painter::PanelGeometry;
    use crate::placement::TailSide;
    use crate::text::UserInterfaceText;

    #[test]
    fn a_long_indication_tells_the_ai_support_session_its_first_page_as_it_shows_it() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let panel_geometry = PanelGeometry {
            panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(520.0, 240.0)),
            tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
            tail_side: TailSide::Top,
            pills_band: None,
            tallest_box_height: 240.0,
        };

        // Exercise
        let indication = Indication {
            text: "Ritira entro il 14 dicembre".to_string(),
            detail: Some(
                "Alle 19:30 al più tardi, presentando la tessera sanitaria della persona a cui è intestata la \
                 ricetta. Se ci va qualcun altro al posto tuo, deve portare una delega firmata da te e una copia \
                 del tuo documento d'identità."
                    .to_string(),
            ),
            target: PixelRect { x: 100.0, y: 100.0, width: 600.0, height: 80.0 },
            caution_level: None,
            suggested_actions: Vec::new(),
        };
        let mut command = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let mut panel_painter =
                    PanelPainter::begin(ui, panel_geometry, 20.0, YELLOW, UserInterfaceText::of(Language::Italian));
                paint_indication_panel(&mut panel_painter, &indication, &mut IndicationPaging::default());
                command = panel_painter.finish().command;
            })
            .drop_without_applying_deltas();

        // Verify
        let shown_page = if let Some(Command::ShowIndicationPage { page_index, page_count, .. }) = command {
            Some((page_index, page_count > 1))
        } else {
            None
        };
        assert_eq!(shown_page, Some((0, true)));
    }

    #[test]
    fn two_suggested_actions_become_the_main_button_and_the_secondary_one_with_their_indices() {
        // Exercise
        let buttons = suggested_action_buttons(&[
            SuggestedAction {
                label: "Mostrami come eliminarla".to_string(),
                request: Request::parse("Voglio eliminare questa email").unwrap(),
                first_step: None,
            },
            SuggestedAction {
                label: "E se ho già pagato?".to_string(),
                request: Request::parse("Cosa faccio se ho già pagato?").unwrap(),
                first_step: None,
            },
        ]);

        // Verify
        let laid_out_buttons: Vec<(&str, ButtonEmphasis, Command)> =
            buttons.iter().map(|button| (button.label.as_str(), button.emphasis, button.command.clone())).collect();
        assert_eq!(
            laid_out_buttons,
            vec![
                ("Mostrami come eliminarla", ButtonEmphasis::Primary, Command::AcceptSuggestedAction { index: 0 }),
                ("E se ho già pagato?", ButtonEmphasis::Secondary, Command::AcceptSuggestedAction { index: 1 }),
            ]
        );
    }
}
