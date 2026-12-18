use cyrano_ai_support_session::{CautionLevel, ClickStep, Guidance, Step};
use serde_json::{Value, json};

use crate::eval_cases::GuidanceKind;
use crate::reports::pixel_rect_json;

/// A guidance as JSON, with its kind and the fields of that kind.
pub(crate) fn guidance_json(guidance: &Guidance) -> Value {
    let kind = GuidanceKind::of(guidance).name();
    match guidance {
        Guidance::Step(Step::Click(click_step)) => click_step_json(click_step),
        Guidance::Step(Step::Manual(manual_step)) => json!({
            "kind": kind,
            "instruction": manual_step.instruction,
            "detail": manual_step.detail,
            "recovery": manual_step.recovery,
            "completes_request": manual_step.completes_request,
            "caution_level": manual_step.caution_level.map(caution_level_name),
        }),
        Guidance::Indication(indication) => json!({
            "kind": kind,
            "text": indication.text,
            "detail": indication.detail,
            "target": pixel_rect_json(indication.target),
            "caution_level": indication.caution_level.map(caution_level_name),
            "suggested_actions": indication
                .suggested_actions
                .iter()
                .map(|suggested_action| json!({
                    "label": suggested_action.label,
                    "request": suggested_action.request.text(),
                    "first_step": suggested_action.first_step.as_ref().map(click_step_json),
                }))
                .collect::<Vec<_>>(),
        }),
        Guidance::Done { message, announce } => json!({ "kind": kind, "message": message, "announce": announce }),
        Guidance::Wait | Guidance::CannotHelp => json!({ "kind": kind }),
    }
}

fn click_step_json(click_step: &ClickStep) -> Value {
    json!({
        "kind": GuidanceKind::of(&Guidance::Step(Step::Click(click_step.clone()))).name(),
        "instruction": click_step.instruction,
        "detail": click_step.detail,
        "target": pixel_rect_json(click_step.target),
        "recovery": click_step.recovery,
        "completes_request": click_step.completes_request,
        "caution_level": click_step.caution_level.map(caution_level_name),
    })
}

fn caution_level_name(caution_level: CautionLevel) -> &'static str {
    match caution_level {
        CautionLevel::Confirm => "confirm",
        CautionLevel::Danger => "danger",
        CautionLevel::Scam => "scam",
    }
}
