use cyrano_ai_support_session::{CautionLevel, Phase};
use cyrano_theme::{RED, YELLOW};
use eframe::egui::Color32;

use crate::theme::{SCAM_DIMMING, TARGET_DIMMING};

/// How the caution that a phase shows looks: Cyrano's yellow without one or at
/// the Confirm level, red at the Danger and Scam levels, and the screen
/// dimmed in red at the Scam level. The mascot, the pills and the main button
/// keep Cyrano's yellow at every level, so that he reads as the same helper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CautionLook {
    /// The level shown, if any.
    pub(crate) level: Option<CautionLevel>,
    /// The ring around the target, the panel's border and its tail's outline.
    pub(crate) accent: Color32,
    /// Around the target.
    pub(crate) dimming: Color32,
}

impl CautionLook {
    pub(crate) fn of(level: Option<CautionLevel>) -> CautionLook {
        match level {
            None | Some(CautionLevel::Confirm) => CautionLook { level, accent: YELLOW, dimming: TARGET_DIMMING },
            Some(CautionLevel::Danger) => CautionLook { level, accent: RED, dimming: TARGET_DIMMING },
            Some(CautionLevel::Scam) => CautionLook { level, accent: RED, dimming: SCAM_DIMMING },
        }
    }

    /// The look of the caution that `phase` shows: a step's, or an
    /// indication's.
    pub(crate) fn of_phase(phase: &Phase) -> CautionLook {
        let level = match phase {
            Phase::ClickStep { step, .. } => step.caution_level,
            Phase::ManualStep { step, .. } => step.caution_level,
            Phase::Indication { indication, .. } => indication.caution_level,
            Phase::Idle
            | Phase::Listening { .. }
            | Phase::Transcribing
            | Phase::NotHeard
            | Phase::Looking { .. }
            | Phase::Hidden
            | Phase::Checking { .. }
            | Phase::Done { .. }
            | Phase::CannotHelp
            | Phase::RemoteSupportSession { .. }
            | Phase::HelperCall { .. }
            | Phase::MissedCall { .. }
            | Phase::UpdateOffer
            | Phase::Problem { .. } => None,
        };
        CautionLook::of(level)
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{ClickStep, Indication, PixelRect};

    use super::*;

    #[test]
    fn an_indication_at_the_scam_level_rings_in_red_and_dims_the_screen_in_red() {
        // Setup SUT
        let phase = Phase::Indication {
            indication: Indication {
                text: "Non pagare e non rispondere".to_string(),
                detail: None,
                target: PixelRect { x: 40.0, y: 80.0, width: 640.0, height: 560.0 },
                caution_level: Some(CautionLevel::Scam),
                suggested_actions: Vec::new(),
            },
        };

        // Exercise
        let caution_look = CautionLook::of_phase(&phase);

        // Verify
        assert_eq!((caution_look.accent, caution_look.dimming), (RED, SCAM_DIMMING));
    }

    #[test]
    fn a_click_step_at_the_danger_level_rings_in_red_and_dims_the_screen_as_any_other() {
        // Setup SUT
        let phase = Phase::ClickStep {
            number: 1,
            step: ClickStep {
                instruction: "Clicca su «Scarica»".to_string(),
                detail: None,
                target: PixelRect { x: 10.0, y: 10.0, width: 100.0, height: 40.0 },
                recovery: false,
                completes_request: false,
                caution_level: Some(CautionLevel::Danger),
            },
            ends_with_next_button: false,
        };

        // Exercise
        let caution_look = CautionLook::of_phase(&phase);

        // Verify
        assert_eq!((caution_look.accent, caution_look.dimming), (RED, TARGET_DIMMING));
    }
}
