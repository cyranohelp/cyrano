use cyrano_ai_support_session::{CautionLevel, Phase};

/// Cyrano's expression: smiling, as he usually is; neutral, with a flat mouth, at
/// a caution of the Danger level; worried, with a slanted brow and an open
/// frown, at the Scam level. The expression follows the caution of the guidance
/// shown, for as long as it is shown: a step of the Danger level keeps him
/// neutral, and an indication about a likely scam stays worried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MascotExpression {
    Smiling,
    Neutral,
    Worried,
}

impl MascotExpression {
    pub(crate) fn for_phase(phase: &Phase) -> MascotExpression {
        let caution_level = match phase {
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
        match caution_level {
            None | Some(CautionLevel::Confirm) => MascotExpression::Smiling,
            Some(CautionLevel::Danger) => MascotExpression::Neutral,
            Some(CautionLevel::Scam) => MascotExpression::Worried,
        }
    }
}

#[cfg(test)]
mod tests {
    use cyrano_ai_support_session::{ClickStep, Indication, ManualStep, PixelRect};

    use super::*;

    #[test]
    fn an_indication_about_a_likely_scam_shows_him_worried() {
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

        // Exercise and verify
        assert_eq!(MascotExpression::for_phase(&phase), MascotExpression::Worried);
    }

    #[test]
    fn a_step_with_a_danger_caution_keeps_him_neutral() {
        // Setup SUT
        let phase = Phase::ManualStep {
            number: 2,
            step: ManualStep {
                instruction: "Leggi il codice.".to_string(),
                detail: None,
                recovery: false,
                completes_request: true,
                caution_level: Some(CautionLevel::Danger),
            },
        };

        // Exercise and verify
        assert_eq!(MascotExpression::for_phase(&phase), MascotExpression::Neutral);
    }

    #[test]
    fn a_step_with_a_confirm_caution_leaves_him_smiling() {
        // Setup SUT
        let phase = Phase::ClickStep {
            number: 1,
            step: ClickStep {
                instruction: "Clicca su «Paga»".to_string(),
                detail: Some("Attenzione: paga 84,30 €.".to_string()),
                target: PixelRect { x: 10.0, y: 10.0, width: 100.0, height: 40.0 },
                recovery: false,
                completes_request: false,
                caution_level: Some(CautionLevel::Confirm),
            },
            ends_with_next_button: false,
        };

        // Exercise and verify
        assert_eq!(MascotExpression::for_phase(&phase), MascotExpression::Smiling);
    }
}
