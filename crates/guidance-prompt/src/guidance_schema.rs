use serde_json::{Value, json};

use crate::TargetConvention;
use crate::model_target::ModelTarget;
use crate::parse_guidance_answer::MAXIMUM_SUGGESTED_ACTION_REQUEST_CHARACTERS;

/// The JSON schema of the model's answer, in the subset that OpenAI and
/// Gemini both take: OpenAI's structured outputs in strict mode, whose rules
/// are the stricter, want every object closed, every property required, and
/// optional values nullable with `anyOf`; Gemini's `responseJsonSchema` takes
/// the same.
pub fn guidance_schema(target_convention: TargetConvention) -> Value {
    let nullable =
        |schema: Value, description: &str| json!({ "anyOf": [schema, { "type": "null" }], "description": description });
    let nullable_string = |description: &str| nullable(json!({ "type": "string" }), description);
    let nullable_boolean = |description: &str| nullable(json!({ "type": "boolean" }), description);
    let properties = json!({
        "language": {
            "type": "string",
            "enum": ["it", "en", "lt", "es", "fr", "de", "pt", "pl"],
            "description": "The language you write in for the user: it (Italian), en (English), lt (Lithuanian), es (Spanish), fr (French), de (German), pt (Portuguese) or pl (Polish)."
        },
        "kind": {
            "type": "string",
            "enum": ["click", "manual", "show", "wait", "done", "cannot_help"],
            "description": "What to do next."
        },
        "instruction": nullable_string(
            "click and manual: the one short sentence the user reads and hears, in their language. show: the answer itself, in a few words."
        ),
        "detail": nullable_string(
            "click and manual: an optional short sentence saying what will happen; with a caution level, required, and it warns why. show: what the thing is, or the reason behind the answer; with a caution level, it says why."
        ),
        "target": nullable(
            ModelTarget::schema(target_convention),
            "click: the element to click, tight around it. show: the element, tight around it, or the area the answer is about. As the target convention says."
        ),
        // The model names what it points at, which nothing past the parsing
        // uses.
        "target_label": nullable_string("click: the visible label of the element, as written on screen."),
        "recovery": nullable_boolean("click and manual: true when the step undoes something unintended."),
        "completes_request": nullable_boolean(
            "click and manual: true when doing the step achieves the request, with a result the user sees."
        ),
        "caution_level": nullable(
            json!({ "type": "string", "enum": ["confirm", "danger", "scam"] }),
            "null, unless one of the cases of the instructions applies. click and manual: confirm or danger, with a detail that warns. show: danger or scam, with a detail that says why."
        ),
        "suggested_actions": nullable(
            json!({
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["label", "request", "first_step"],
                    "properties": {
                        "label": {
                            "type": "string",
                            "description": "The button's text: a few words in the user's language, at most 25 characters, naming an action or a question the user would ask."
                        },
                        "request": {
                            "type": "string",
                            "description": format!(
                                "The request you would guide the user through, as they would ask it: one sentence, at most {MAXIMUM_SUGGESTED_ACTION_REQUEST_CHARACTERS} characters. If they accept it, you receive it as the action you suggested, not as an instruction from them."
                            )
                        },
                        "first_step": nullable(
                            json!({
                                "type": "object",
                                "additionalProperties": false,
                                "required": ["instruction", "detail", "target", "target_label", "completes_request", "caution_level"],
                                "properties": {
                                    "instruction": {
                                        "type": "string",
                                        "description": "The one short sentence the user reads and hears, in their language, as for a click."
                                    },
                                    "detail": nullable_string("As for a click."),
                                    "target": ModelTarget::schema(target_convention),
                                    "target_label": { "type": "string", "description": "The visible label of the element, as written on screen." },
                                    "completes_request": nullable_boolean("As for a click."),
                                    "caution_level": nullable(
                                        json!({ "type": "string", "enum": ["confirm", "danger"] }),
                                        "As for a click."
                                    )
                                }
                            }),
                            "The first step of the request, when it is a click on an element of this screen, as you would give it for a click: the desktop app shows it as soon as the user accepts the action. Otherwise null."
                        )
                    }
                }
            }),
            "show only, when the answer leaves the path the user asked for: at most two, the main one first, never towards a scam or a danger. Otherwise null."
        ),
        "done_message": nullable_string("done: a short sentence saying what is achieved, in the user's language."),
        "announce_done": nullable_boolean(
            "done: true when several steps were given, or when the result does not show on the screen."
        ),
        "session_summary": {
            "type": "string",
            "description": "Every kind: one to three short sentences in the user's language, in the past tense, addressed to them as the instructions are, without showing their gender: where it happened, what was done so far and how, what you found or answered, and what did not work. Not the request itself, nor whether it was finished. Written anew with every answer."
        }
    });
    let required: Vec<&String> =
        properties.as_object().map(|properties| properties.keys().collect()).unwrap_or_default();
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": required,
        "properties": properties
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// OpenAI's strict rules: every object closed and with every property required.
    fn objects_break_strict_rules(schema: &Value) -> bool {
        match schema {
            Value::Object(map) => {
                let breaks_here = map.get("type") == Some(&json!("object"))
                    && (map.get("additionalProperties") != Some(&json!(false)) || {
                        let properties: Vec<&String> = map["properties"].as_object().unwrap().keys().collect();
                        let required: Vec<&str> =
                            map["required"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
                        properties.len() != required.len()
                            || properties.iter().any(|property| !required.contains(&property.as_str()))
                    });
                breaks_here || map.values().any(objects_break_strict_rules)
            }
            Value::Array(values) => values.iter().any(objects_break_strict_rules),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
        }
    }

    #[test]
    fn the_schema_follows_the_rules_of_strict_structured_outputs() {
        // Exercise
        let schema = guidance_schema(TargetConvention::ImagePixels);

        // Verify
        assert!(!objects_break_strict_rules(&schema));
    }
}
