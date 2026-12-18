use cyrano_cloud_protocol::{GuidanceAnswer, GuidanceRequest, QueryReason, StepOutcome};
use serde_json::json;

/// The size of the click step's target, in the sent image's pixels.
const TARGET_WIDTH: f64 = 100.0;
const TARGET_HEIGHT: f64 = 50.0;

/// The model's answer to one query: for the request, a click step whose
/// target is in the middle of the image that the query's text says it sent;
/// once the user has clicked inside it, done. Anything else cannot help, so
/// that a query text that no longer says the image's size fails the smoke
/// test, as does a click that missed the target, which ends the AI support
/// session without a query. Each answer is a response of its own, which the
/// next query continues. Each is written in the language that the query asks
/// for.
pub(crate) fn fake_guidance(guidance_request: &GuidanceRequest) -> GuidanceAnswer {
    let null = serde_json::Value::Null;
    let answer_in_language =
        |kind: &str, instruction: Option<&str>, target: serde_json::Value, done_message: serde_json::Value| {
            let mut answer = answer(kind, instruction, target, done_message);
            answer["language"] = json!(guidance_request.language);
            answer
        };
    let cannot_help = || ("resp_fake_cannot_help", answer_in_language("cannot_help", None, null.clone(), null.clone()));
    let (response_id, answer) = match guidance_request.reason {
        QueryReason::Request => {
            let Some((image_width, image_height)) = image_size(&guidance_request.query_text) else {
                return guidance_answer(cannot_help());
            };
            let target = json!({
                "x": (image_width - TARGET_WIDTH) / 2.0,
                "y": (image_height - TARGET_HEIGHT) / 2.0,
                "width": TARGET_WIDTH,
                "height": TARGET_HEIGHT,
            });
            ("resp_fake_click", answer_in_language("click", Some("Click here"), target, null.clone()))
        }
        QueryReason::StepOutcome { outcome: StepOutcome::ClickedInsideTarget } => {
            ("resp_fake_done", answer_in_language("done", None, null.clone(), json!("Done.")))
        }
        QueryReason::StepOutcome { outcome: StepOutcome::ClickedOutsideTarget | StepOutcome::PressedNext }
        | QueryReason::WaitOver
        | QueryReason::FollowUp
        | QueryReason::SuggestedActionAccepted
        | QueryReason::AnswerOutdated => cannot_help(),
    };
    guidance_answer((response_id, answer))
}

/// The wire answer of a response's ID and its answer.
fn guidance_answer((response_id, answer): (&str, serde_json::Value)) -> GuidanceAnswer {
    GuidanceAnswer::Answered { response_id: response_id.to_string(), answer_text: answer.to_string() }
}

/// An answer in the schema that the desktop app asks for, but for its
/// language, with a session summary that the memory keeps.
fn answer(
    kind: &str,
    instruction: Option<&str>,
    target: serde_json::Value,
    done_message: serde_json::Value,
) -> serde_json::Value {
    json!({
        "kind": kind,
        "instruction": instruction,
        "detail": null,
        "target": target,
        "target_label": null,
        "recovery": false,
        "completes_request": false,
        "done_message": done_message,
        "announce_done": true,
        "session_summary": "In the smoke test you were shown one step.",
    })
}

/// The image's size, from the query text's last sentence: «The screenshot
/// is 1280 by 800 pixels.»
fn image_size(query_text: &str) -> Option<(f64, f64)> {
    let size = query_text.rsplit_once("The screenshot is ")?.1.strip_suffix(" pixels.")?;
    let (width, height) = size.split_once(" by ")?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_guidance_query_gets_a_click_step_in_the_middle_of_the_image() {
        // Setup SUT
        let guidance_request: GuidanceRequest = serde_json::from_str(
            r#"{"language":"en","reason":{"kind":"request"},"instructions":"Guide the user.","answer_schema":{},
                "previous_response_id":null,"screenshot_jpeg_base64":"/9j/",
                "query_text":"The user asked: «I want to scan a document»\n\nThe screenshot is 1280 by 800 pixels."}"#,
        )
        .unwrap();

        // Exercise
        let guidance_answer = fake_guidance(&guidance_request);

        // Verify
        let GuidanceAnswer::Answered { answer_text, .. } = guidance_answer else { panic!("{guidance_answer:?}") };
        let answer: serde_json::Value = serde_json::from_str(&answer_text).unwrap();
        assert_eq!(answer["target"], json!({ "x": 590.0, "y": 375.0, "width": 100.0, "height": 50.0 }));
    }

    #[test]
    fn the_guidance_is_written_in_the_language_that_the_query_asks_for() {
        // Setup SUT
        let guidance_request: GuidanceRequest = serde_json::from_str(
            r#"{"language":"lt","reason":{"kind":"request"},"instructions":"Guide the user.","answer_schema":{},
                "previous_response_id":null,"screenshot_jpeg_base64":"/9j/",
                "query_text":"The user asked: «Noriu nuskaityti dokumentą»\n\nThe screenshot is 1280 by 800 pixels."}"#,
        )
        .unwrap();

        // Exercise
        let guidance_answer = fake_guidance(&guidance_request);

        // Verify
        let GuidanceAnswer::Answered { answer_text, .. } = guidance_answer else { panic!("{guidance_answer:?}") };
        let answer: serde_json::Value = serde_json::from_str(&answer_text).unwrap();
        assert_eq!(answer["language"], json!("lt"));
    }

    #[test]
    fn a_guidance_query_after_a_click_inside_the_target_gets_done() {
        // Setup SUT
        let guidance_request: GuidanceRequest = serde_json::from_str(
            r#"{"language":"en","reason":{"kind":"step_outcome","outcome":"clicked_inside_target"},
                "instructions":"Guide the user.","answer_schema":{},"previous_response_id":"resp_fake_click",
                "screenshot_jpeg_base64":"/9j/","query_text":"The screenshot is 1280 by 800 pixels."}"#,
        )
        .unwrap();

        // Exercise
        let guidance_answer = fake_guidance(&guidance_request);

        // Verify
        let GuidanceAnswer::Answered { answer_text, .. } = guidance_answer else { panic!("{guidance_answer:?}") };
        let answer: serde_json::Value = serde_json::from_str(&answer_text).unwrap();
        assert_eq!(answer["kind"], "done");
    }

    #[test]
    fn a_guidance_query_after_the_next_button_cannot_be_helped() {
        // Setup SUT
        let guidance_request: GuidanceRequest = serde_json::from_str(
            r#"{"language":"en","reason":{"kind":"step_outcome","outcome":"pressed_next"},
                "instructions":"Guide the user.","answer_schema":{},"previous_response_id":"resp_fake_click",
                "screenshot_jpeg_base64":"/9j/","query_text":"The screenshot is 1280 by 800 pixels."}"#,
        )
        .unwrap();

        // Exercise
        let guidance_answer = fake_guidance(&guidance_request);

        // Verify
        let GuidanceAnswer::Answered { answer_text, .. } = guidance_answer else { panic!("{guidance_answer:?}") };
        let answer: serde_json::Value = serde_json::from_str(&answer_text).unwrap();
        assert_eq!(answer["kind"], "cannot_help");
    }
}
