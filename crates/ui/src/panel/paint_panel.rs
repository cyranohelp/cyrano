use cyrano_ai_support_session::{Phase, Voice};
use eframe::egui::{Painter, Ui};

use crate::caution_look::CautionLook;
use crate::panel::indication::{IndicationPaging, paint_indication_panel};
use crate::panel::message_panels::{
    paint_cannot_help_panel, paint_done_panel, paint_not_heard_panel, paint_problem_panel, paint_update_offer_panel,
    update_offer_height,
};
use crate::panel::paint_checking_panel::paint_checking_panel;
use crate::panel::paint_listening_panel::paint_listening_panel;
use crate::panel::paint_looking_panel::paint_looking_panel;
use crate::panel::panel_painter::{PanelGeometry, PanelOutput, PanelPainter};
use crate::panel::pills::{Pill, pills_for_phase};
use crate::panel::remote_support_session::{
    helper_call_height, missed_call_height, paint_helper_call_panel, paint_missed_call_panel,
    paint_remote_support_session_panel, remote_support_session_animates, remote_support_session_padding,
    remote_support_session_width,
};
use crate::panel::step_panels::{paint_click_step_panel, paint_manual_step_panel};
use crate::text::UserInterfaceText;
use crate::theme::{PANEL_WIDTH, STEP_PADDING};

/// Paints the panel for `phase` in `panel_geometry`, with its pills. Returns
/// `None` while idle, when only the tray icon and the shortcut are there, and
/// while hidden.
pub(crate) fn paint_panel(
    ui: &mut Ui,
    panel_geometry: PanelGeometry,
    phase: &Phase,
    voice: Voice,
    time: f64,
    user_interface_text: &'static UserInterfaceText,
    indication_paging: &mut IndicationPaging,
) -> Option<PanelOutput> {
    if matches!(phase, Phase::Idle | Phase::Hidden) {
        return None;
    }
    // Before the box, which clips what follows to itself.
    let pill_command = panel_geometry.pills_band.and_then(|pills_band| {
        Pill::paint_row(ui, &pills_for_phase(phase, voice), pills_band, time, user_interface_text)
    });
    let padding = panel_padding(phase);
    let accent = CautionLook::of_phase(phase).accent;
    let mut panel_painter = PanelPainter::begin(ui, panel_geometry, padding, accent, user_interface_text);
    match phase {
        Phase::Idle | Phase::Hidden => {}
        Phase::Listening { levels, transcript } => paint_listening_panel(&mut panel_painter, levels, transcript, time),
        Phase::Transcribing => paint_looking_panel(&mut panel_painter, None, false, time),
        Phase::NotHeard => paint_not_heard_panel(&mut panel_painter),
        Phase::Looking { request, told_to_wait } => {
            paint_looking_panel(&mut panel_painter, Some(request), *told_to_wait, time)
        }
        Phase::Checking { told_to_wait, .. } => paint_checking_panel(&mut panel_painter, *told_to_wait, time),
        Phase::ClickStep { number, step, ends_with_next_button, .. } => {
            paint_click_step_panel(&mut panel_painter, *number, step, *ends_with_next_button);
        }
        Phase::ManualStep { number, step, .. } => paint_manual_step_panel(&mut panel_painter, *number, step),
        Phase::Indication { indication, .. } => {
            paint_indication_panel(&mut panel_painter, indication, indication_paging);
        }
        Phase::Done { message } => paint_done_panel(&mut panel_painter, message.as_deref()),
        Phase::CannotHelp => paint_cannot_help_panel(&mut panel_painter),
        Phase::RemoteSupportSession { helper, remote_support_session_phase } => {
            paint_remote_support_session_panel(&mut panel_painter, helper, *remote_support_session_phase);
        }
        Phase::HelperCall { helper } => paint_helper_call_panel(&mut panel_painter, helper, time),
        Phase::MissedCall { helper } => paint_missed_call_panel(&mut panel_painter, helper),
        Phase::UpdateOffer => paint_update_offer_panel(&mut panel_painter),
        Phase::Problem { problem } => paint_problem_panel(&mut panel_painter, *problem),
    }
    let mut panel_output = panel_painter.finish();
    panel_output.command = panel_output.command.or(pill_command);
    Some(panel_output)
}

/// Inside the border of the panel's box in `phase`.
fn panel_padding(phase: &Phase) -> f32 {
    match phase {
        Phase::ClickStep { .. } | Phase::ManualStep { .. } | Phase::Indication { .. } => STEP_PADDING,
        Phase::RemoteSupportSession { remote_support_session_phase, .. } => {
            remote_support_session_padding(*remote_support_session_phase)
        }
        Phase::Idle
        | Phase::Hidden
        | Phase::Listening { .. }
        | Phase::Transcribing
        | Phase::NotHeard
        | Phase::Looking { .. }
        | Phase::Checking { .. }
        | Phase::Done { .. }
        | Phase::CannotHelp
        | Phase::HelperCall { .. }
        | Phase::MissedCall { .. }
        | Phase::UpdateOffer
        | Phase::Problem { .. } => 28.0,
    }
}

/// The panel's width in `phase`: the one width of every panel, but for a
/// connected remote support session's smaller window.
pub(crate) fn panel_width(phase: &Phase) -> f32 {
    match phase {
        Phase::RemoteSupportSession { remote_support_session_phase, .. } => {
            remote_support_session_width(*remote_support_session_phase)
        }
        Phase::Idle
        | Phase::Hidden
        | Phase::Listening { .. }
        | Phase::Transcribing
        | Phase::NotHeard
        | Phase::Looking { .. }
        | Phase::Checking { .. }
        | Phase::Done { .. }
        | Phase::CannotHelp
        | Phase::HelperCall { .. }
        | Phase::MissedCall { .. }
        | Phase::UpdateOffer
        | Phase::Problem { .. }
        | Phase::ClickStep { .. }
        | Phase::ManualStep { .. }
        | Phase::Indication { .. } => PANEL_WIDTH,
    }
}

/// The panel's height in `phase`, border included, where it is known before
/// the panel is painted, so that its window opens at its height: the helper
/// call's, the missed call's and the update offer's, which may open from
/// idle; `None` where the
/// window learns it from the panel's first frame.
pub(crate) fn known_panel_height(
    phase: &Phase,
    painter: &Painter,
    user_interface_text: &UserInterfaceText,
) -> Option<f32> {
    match phase {
        Phase::HelperCall { helper } => Some(helper_call_height(
            painter,
            PANEL_WIDTH,
            panel_padding(phase),
            helper,
            user_interface_text.remote_support_session,
        )),
        Phase::MissedCall { helper } => Some(missed_call_height(
            painter,
            PANEL_WIDTH,
            panel_padding(phase),
            helper,
            user_interface_text.remote_support_session,
        )),
        Phase::UpdateOffer => {
            Some(update_offer_height(painter, PANEL_WIDTH, panel_padding(phase), user_interface_text))
        }
        Phase::Idle
        | Phase::Hidden
        | Phase::Listening { .. }
        | Phase::Transcribing
        | Phase::NotHeard
        | Phase::Looking { .. }
        | Phase::Checking { .. }
        | Phase::ClickStep { .. }
        | Phase::ManualStep { .. }
        | Phase::Indication { .. }
        | Phase::Done { .. }
        | Phase::CannotHelp
        | Phase::RemoteSupportSession { .. }
        | Phase::Problem { .. } => None,
    }
}

/// Whether `phase` animates, and so needs repainting without a new state.
pub(crate) fn panel_animates(phase: &Phase, voice: Voice) -> bool {
    match phase {
        Phase::Listening { .. } | Phase::Transcribing | Phase::Looking { .. } | Phase::Checking { .. } => true,
        // The ring pulses out of the caller's photo.
        Phase::HelperCall { .. } => true,
        // The pill that shows the voice reading pulses.
        Phase::ClickStep { .. } | Phase::ManualStep { .. } | Phase::Indication { .. } => match voice {
            Voice::Speaking => true,
            Voice::Off | Voice::Silent => false,
        },
        Phase::RemoteSupportSession { remote_support_session_phase, .. } => {
            remote_support_session_animates(*remote_support_session_phase)
        }
        Phase::Idle
        | Phase::Hidden
        | Phase::NotHeard
        | Phase::Done { .. }
        | Phase::CannotHelp
        | Phase::MissedCall { .. }
        | Phase::UpdateOffer
        | Phase::Problem { .. } => false,
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{Helper, Language};
    use cyrano_theme::Typeface;
    use eframe::egui::{Context, RawInput, Rect, pos2};

    use super::*;
    use crate::placement::TailSide;

    #[test]
    fn the_helper_calls_known_height_is_the_height_its_painting_needs() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let user_interface_text = UserInterfaceText::of(Language::German);

        // Exercise
        let helper = Helper { id: "andrea".to_string(), name: "Andrea Maria Giovanna Rossi".to_string(), photo: None };
        let phase = Phase::HelperCall { helper };
        let mut heights = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let known_height = known_panel_height(&phase, ui.painter(), user_interface_text).unwrap();
                let panel_geometry = PanelGeometry {
                    panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(panel_width(&phase), known_height)),
                    tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
                    tail_side: TailSide::Top,
                    pills_band: None,
                    tallest_box_height: 720.0,
                };
                let painted_height = paint_panel(
                    ui,
                    panel_geometry,
                    &phase,
                    Voice::Off,
                    0.0,
                    user_interface_text,
                    &mut IndicationPaging::default(),
                )
                .unwrap()
                .height;
                heights = Some((known_height, painted_height));
            })
            .drop_without_applying_deltas();

        // Verify
        let (known_height, painted_height) = heights.unwrap();
        assert_eq!(known_height, painted_height);
    }

    #[test]
    fn the_missed_calls_known_height_is_the_height_its_painting_needs() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let user_interface_text = UserInterfaceText::of(Language::French);

        // Exercise
        let helper = Helper { id: "andrea".to_string(), name: "Andrea Maria Giovanna Rossi".to_string(), photo: None };
        let phase = Phase::MissedCall { helper };
        let mut heights = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let known_height = known_panel_height(&phase, ui.painter(), user_interface_text).unwrap();
                let panel_geometry = PanelGeometry {
                    panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(panel_width(&phase), known_height)),
                    tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
                    tail_side: TailSide::Top,
                    pills_band: None,
                    tallest_box_height: 720.0,
                };
                let painted_height = paint_panel(
                    ui,
                    panel_geometry,
                    &phase,
                    Voice::Off,
                    0.0,
                    user_interface_text,
                    &mut IndicationPaging::default(),
                )
                .unwrap()
                .height;
                heights = Some((known_height, painted_height));
            })
            .drop_without_applying_deltas();

        // Verify
        let (known_height, painted_height) = heights.unwrap();
        assert_eq!(known_height, painted_height);
    }

    #[test]
    fn the_update_offers_known_height_is_the_height_its_painting_needs() {
        // Setup SUT
        let context = Context::default();
        Typeface::install(&context);
        let user_interface_text = UserInterfaceText::of(Language::French);

        // Exercise
        let phase = Phase::UpdateOffer;
        let mut heights = None;
        context
            .run_ui(RawInput::default(), |ui| {
                let known_height = known_panel_height(&phase, ui.painter(), user_interface_text).unwrap();
                let panel_geometry = PanelGeometry {
                    panel_box: Rect::from_min_max(pos2(0.0, 0.0), pos2(panel_width(&phase), known_height)),
                    tail_rect: Rect::from_min_max(pos2(0.0, -28.0), pos2(40.0, 0.0)),
                    tail_side: TailSide::Top,
                    pills_band: None,
                    tallest_box_height: 720.0,
                };
                let painted_height = paint_panel(
                    ui,
                    panel_geometry,
                    &phase,
                    Voice::Off,
                    0.0,
                    user_interface_text,
                    &mut IndicationPaging::default(),
                )
                .unwrap()
                .height;
                heights = Some((known_height, painted_height));
            })
            .drop_without_applying_deltas();

        // Verify
        let (known_height, painted_height) = heights.unwrap();
        assert_eq!(known_height, painted_height);
    }
}
