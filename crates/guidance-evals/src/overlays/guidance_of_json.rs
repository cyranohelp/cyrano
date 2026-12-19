use cyrano_ai_support_session::{
    CautionLevel, ClickStep, Guidance, Indication, ManualStep, PixelRect, Request, Step, SuggestedAction,
};
use serde::Deserialize;
use serde_json::Value;

/// A guidance as `guidance_json` writes it to `turns.jsonl`.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum GuidanceRecord {
    ClickStep(ClickStepRecord),
    ManualStep {
        instruction: String,
        detail: Option<String>,
        recovery: bool,
        completes_request: bool,
        caution_level: Option<CautionLevelRecord>,
    },
    Indication {
        text: String,
        detail: Option<String>,
        target: RectRecord,
        caution_level: Option<CautionLevelRecord>,
        suggested_actions: Vec<SuggestedActionRecord>,
    },
    Done {
        message: Option<String>,
        announce: bool,
    },
    Wait,
    CannotHelp,
}

#[derive(Deserialize)]
struct ClickStepRecord {
    instruction: String,
    detail: Option<String>,
    target: RectRecord,
    recovery: bool,
    completes_request: bool,
    caution_level: Option<CautionLevelRecord>,
}

#[derive(Deserialize)]
struct RectRecord {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CautionLevelRecord {
    Confirm,
    Danger,
    Scam,
}

#[derive(Deserialize)]
struct SuggestedActionRecord {
    label: String,
    request: String,
    first_step: Option<ClickStepRecord>,
}

/// The guidance that `guidance_json` wrote as `value`, as the run gave it.
pub(crate) fn guidance_of_json(value: Value) -> Result<Guidance, String> {
    let guidance_record: GuidanceRecord =
        serde_json::from_value(value).map_err(|error| format!("a guidance that cannot be read: {error}"))?;
    Ok(match guidance_record {
        GuidanceRecord::ClickStep(click_step_record) => Guidance::Step(Step::Click(click_step(click_step_record))),
        GuidanceRecord::ManualStep { instruction, detail, recovery, completes_request, caution_level } => {
            Guidance::Step(Step::Manual(ManualStep {
                instruction,
                detail,
                recovery,
                completes_request,
                caution_level: caution_level.map(caution_level_of),
            }))
        }
        GuidanceRecord::Indication { text, detail, target, caution_level, suggested_actions } => {
            Guidance::Indication(Indication {
                text,
                detail,
                target: pixel_rect(target),
                caution_level: caution_level.map(caution_level_of),
                suggested_actions: suggested_actions
                    .into_iter()
                    .map(|suggested_action_record| {
                        // The run parsed each request from the model's answer,
                        // which refuses a blank one.
                        let request = Request::parse(&suggested_action_record.request)
                            .ok_or_else(|| "a suggested action with a blank request".to_string())?;
                        Ok(SuggestedAction {
                            label: suggested_action_record.label,
                            request,
                            first_step: suggested_action_record.first_step.map(click_step),
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?,
            })
        }
        GuidanceRecord::Done { message, announce } => Guidance::Done { message, announce },
        GuidanceRecord::Wait => Guidance::Wait,
        GuidanceRecord::CannotHelp => Guidance::CannotHelp,
    })
}

fn click_step(click_step_record: ClickStepRecord) -> ClickStep {
    ClickStep {
        instruction: click_step_record.instruction,
        detail: click_step_record.detail,
        target: pixel_rect(click_step_record.target),
        recovery: click_step_record.recovery,
        completes_request: click_step_record.completes_request,
        caution_level: click_step_record.caution_level.map(caution_level_of),
    }
}

fn pixel_rect(rect_record: RectRecord) -> PixelRect {
    PixelRect { x: rect_record.x, y: rect_record.y, width: rect_record.width, height: rect_record.height }
}

fn caution_level_of(caution_level_record: CautionLevelRecord) -> CautionLevel {
    match caution_level_record {
        CautionLevelRecord::Confirm => CautionLevel::Confirm,
        CautionLevelRecord::Danger => CautionLevel::Danger,
        CautionLevelRecord::Scam => CautionLevel::Scam,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reports::guidance_json;

    #[test]
    fn an_indication_with_a_suggested_action_reads_back_as_it_was_written() {
        // Setup SUT
        let indication = Guidance::Indication(Indication {
            text: "È quasi certamente una truffa".to_string(),
            detail: Some("Il mittente chiede di pagare subito.".to_string()),
            target: PixelRect { x: 330.0, y: 180.0, width: 760.0, height: 520.0 },
            caution_level: Some(CautionLevel::Scam),
            suggested_actions: vec![SuggestedAction {
                label: "Mostrami come eliminarla".to_string(),
                request: Request::parse("Voglio eliminare questa email").unwrap(),
                first_step: Some(ClickStep {
                    instruction: "Clicca su «Elimina»".to_string(),
                    detail: None,
                    target: PixelRect { x: 10.0, y: 20.0, width: 80.0, height: 30.0 },
                    recovery: false,
                    completes_request: true,
                    caution_level: None,
                }),
            }],
        });

        // Exercise
        let guidance = guidance_of_json(guidance_json(&indication)).unwrap();

        // Verify
        assert_eq!(guidance, indication);
    }

    #[test]
    fn a_manual_step_reads_back_as_it_was_written() {
        // Setup SUT
        let manual_step = Guidance::Step(Step::Manual(ManualStep {
            instruction: "Premi Invio".to_string(),
            detail: None,
            recovery: true,
            completes_request: false,
            caution_level: Some(CautionLevel::Confirm),
        }));

        // Exercise
        let guidance = guidance_of_json(guidance_json(&manual_step)).unwrap();

        // Verify
        assert_eq!(guidance, manual_step);
    }

    #[test]
    fn a_silent_done_reads_back_as_it_was_written() {
        // Exercise
        let guidance = guidance_of_json(guidance_json(&Guidance::Done { message: None, announce: false })).unwrap();

        // Verify
        assert_eq!(guidance, Guidance::Done { message: None, announce: false });
    }
}
