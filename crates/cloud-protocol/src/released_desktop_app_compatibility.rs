//! Whether the protocol still serves the desktop apps of the last release.
//! Installed desktop apps lag behind releases, and the server deploys a change
//! of this crate before the release that uses it: a change to a type of this
//! crate must not make the server refuse a request that a released desktop app
//! sends, nor send an answer that it cannot parse.
//!
//! `released-protocol.json`, beside `Cargo.toml`, is the protocol of the last
//! release: for every route that the desktop app calls, its method, its path, and
//! the JSON Schemas of its request and of its answer. The release command
//! writes it, from the types of the release, with
//! `CYRANO_WRITE_PROTOCOL_SNAPSHOT=1 cargo test -p cyrano-cloud-protocol released_desktop_app_compatibility`.
//! A test compares it with the current types: every request that the released
//! desktop app can send must be valid for the current request's schema, and every
//! answer that the current server can send for the released answer's schema.
//! jsoncompat proves each, or finds a value that one sends and the other
//! refuses.
//!
//! The error answers are not compared: the desktop app takes an error code that
//! it does not know for another error, by its status, so the server may add
//! codes.

use std::fs;

use jsoncompat::{CompatibilityResult, Role, SchemaDocument};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    Account, EndConversationRequest, GuidanceAnswer, GuidanceRequest, RedeemInvitationRequest, Route, SpeechStream,
    SpeechStreamRequest, SpeechStreamUsage, TranscriptionStream, TranscriptionStreamRequest, TranscriptionStreamUsage,
};

const SNAPSHOT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/released-protocol.json");

/// Set, the test writes the current protocol as the snapshot of the last
/// release instead of comparing them.
const WRITE_SNAPSHOT_VARIABLE: &str = "CYRANO_WRITE_PROTOCOL_SNAPSHOT";

/// The protocol of the desktop app of one version.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ProtocolSnapshot {
    /// The workspace's version when it was written: the release's.
    version: String,
    routes: Vec<DesktopAppRoute>,
}

/// A route that the desktop app calls.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct DesktopAppRoute {
    method: String,
    path: String,
    /// The schema of the body that the desktop app sends, if it sends one.
    request: Option<Value>,
    /// The schema of the body of a successful answer, if the desktop app reads one.
    answer: Option<Value>,
}

fn schema<Type: JsonSchema>() -> Value {
    let mut schema = schemars::schema_for!(Type).to_value();
    remove_descriptions(&mut schema);
    schema
}

/// The descriptions are the documentation of the types, which the
/// comparison ignores.
fn remove_descriptions(schema: &mut Value) {
    let Value::Object(fields) = schema else {
        return;
    };
    fields.remove("description");
    for (keyword, value) in fields.iter_mut() {
        match (keyword.as_str(), value) {
            // Maps of names to schemas: a property may be called
            // `description`.
            ("properties" | "$defs", Value::Object(schemas)) => schemas.values_mut().for_each(remove_descriptions),
            (_, Value::Array(schemas)) => schemas.iter_mut().for_each(remove_descriptions),
            (_, value) => remove_descriptions(value),
        }
    }
}

/// `schema` as what a serializer writes: serde writes the fields of a type
/// and nothing else, while a schema of an object takes any other property.
fn closed(schema: &Value) -> Value {
    let mut closed_schema = schema.clone();
    close_objects(&mut closed_schema);
    closed_schema
}

fn close_objects(schema: &mut Value) {
    match schema {
        Value::Object(fields) => {
            if fields.contains_key("properties") {
                // Unlike `additionalProperties`, it counts the properties of
                // a `$ref` beside it: those of an enum's newtype variant.
                fields.insert("unevaluatedProperties".to_string(), Value::Bool(false));
            }
            fields.values_mut().for_each(close_objects);
        }
        Value::Array(items) => items.iter_mut().for_each(close_objects),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// The route of `route` as the desktop app calls it, or none for a route that
/// it never calls.
fn desktop_app_route(route: Route) -> Option<DesktopAppRoute> {
    let (request, answer) = match route {
        Route::Account => (None, Some(schema::<Account>())),
        Route::RedeemInvitation => (Some(schema::<RedeemInvitationRequest>()), Some(schema::<Account>())),
        Route::Guidance => (Some(schema::<GuidanceRequest>()), Some(schema::<GuidanceAnswer>())),
        Route::EndConversation => (Some(schema::<EndConversationRequest>()), None),
        Route::TranscriptionStreams => {
            (Some(schema::<TranscriptionStreamRequest>()), Some(schema::<TranscriptionStream>()))
        }
        Route::TranscriptionStreamUsage => (Some(schema::<TranscriptionStreamUsage>()), None),
        Route::SpeechStreams => (Some(schema::<SpeechStreamRequest>()), Some(schema::<SpeechStream>())),
        Route::SpeechStreamUsage => (Some(schema::<SpeechStreamUsage>()), None),
        // People call it, never the desktop app.
        Route::Info => return None,
    };
    Some(DesktopAppRoute { method: route.method().to_string(), path: route.path().to_string(), request, answer })
}

fn current_snapshot() -> ProtocolSnapshot {
    ProtocolSnapshot {
        version: env!("CARGO_PKG_VERSION").to_string(),
        routes: Route::ALL.into_iter().filter_map(desktop_app_route).collect(),
    }
}

/// Why a value that `producer` writes may be refused by `consumer`, or none
/// when jsoncompat proves that `consumer` takes all of them.
fn refusal(producer: &Value, consumer: &Value) -> Option<String> {
    let schema_document = |schema: &Value| SchemaDocument::from_json(schema).expect("schemars writes valid schemas");
    // jsoncompat's deserializer role asks whether every value of its first
    // schema is valid for its second, whichever of them is the released one.
    let compatibility_result =
        jsoncompat::analyze_compat(&schema_document(&closed(producer)), &schema_document(consumer), Role::Deserializer)
            .expect("jsoncompat reads the schemas");
    match compatibility_result {
        CompatibilityResult::Compatible => None,
        CompatibilityResult::Incompatible { counterexample, .. } => Some(format!("for example {counterexample}")),
        CompatibilityResult::Unknown { reason } => {
            Some(format!("as jsoncompat cannot prove that it never does: {reason}"))
        }
    }
}

/// Why the server of `current` cannot serve the desktop app of `released`, one
/// sentence each.
fn incompatibilities(released: &ProtocolSnapshot, current: &ProtocolSnapshot) -> Vec<String> {
    let mut incompatibilities = Vec::new();
    for released_route in &released.routes {
        let route_name = format!("{} {}", released_route.method, released_route.path);
        let Some(current_route) = current.routes.iter().find(|current_route| current_route.path == released_route.path)
        else {
            incompatibilities.push(format!("{route_name}: the route is gone"));
            continue;
        };
        if current_route.method != released_route.method {
            incompatibilities.push(format!("{route_name}: the route now takes {}", current_route.method));
            continue;
        }
        match (&released_route.request, &current_route.request) {
            (Some(released_request), Some(current_request)) => {
                if let Some(refusal) = refusal(released_request, current_request) {
                    incompatibilities
                        .push(format!("{route_name}: the server may refuse a request of the desktop app, {refusal}"));
                }
            }
            (None, Some(_)) => incompatibilities
                .push(format!("{route_name}: the server wants a body that the desktop app does not send")),
            (Some(_), None) | (None, None) => {}
        }
        match (&released_route.answer, &current_route.answer) {
            (Some(released_answer), Some(current_answer)) => {
                if let Some(refusal) = refusal(current_answer, released_answer) {
                    incompatibilities.push(format!(
                        "{route_name}: the desktop app may not parse an answer of the server, {refusal}"
                    ));
                }
            }
            (Some(_), None) => incompatibilities
                .push(format!("{route_name}: the server no longer answers the body the desktop app reads")),
            (None, Some(_)) | (None, None) => {}
        }
    }
    incompatibilities
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_still_serves_the_desktop_apps_of_the_last_release() {
        // Setup SUT
        let current = current_snapshot();
        if std::env::var_os(WRITE_SNAPSHOT_VARIABLE).is_some() {
            let snapshot_json = serde_json::to_string_pretty(&current).unwrap() + "\n";
            fs::write(SNAPSHOT_PATH, snapshot_json).unwrap();
        }
        let released: ProtocolSnapshot = serde_json::from_str(&fs::read_to_string(SNAPSHOT_PATH).unwrap()).unwrap();

        // Exercise
        let incompatibilities = incompatibilities(&released, &current);

        // Verify
        assert!(
            incompatibilities.is_empty(),
            "This change breaks the desktop apps of {}, the last release:\n{}\n\
             Keep the protocol compatible, or break it on purpose: raise the minimum desktop app version in the \
             server's repository to a release that does not need what changed, and write the snapshot again. \
             See docs/releasing.md.",
            released.version,
            incompatibilities.join("\n")
        );
    }

    #[test]
    fn a_request_field_that_the_server_now_requires_breaks_the_released_desktop_app() {
        // Setup SUT
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct ReleasedRequest {
            text: String,
        }
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct CurrentRequest {
            text: String,
            voice: String,
        }
        let released = ProtocolSnapshot {
            version: "0.1.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "POST".to_string(),
                path: "/v1/speech".to_string(),
                request: Some(schema::<ReleasedRequest>()),
                answer: None,
            }],
        };
        let current = ProtocolSnapshot {
            version: "0.2.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "POST".to_string(),
                path: "/v1/speech".to_string(),
                request: Some(schema::<CurrentRequest>()),
                answer: None,
            }],
        };

        // Exercise
        let incompatibilities = incompatibilities(&released, &current);

        // Verify
        assert_eq!(incompatibilities.len(), 1, "{incompatibilities:?}");
        assert!(
            incompatibilities[0].starts_with("POST /v1/speech: the server may refuse a request of the desktop app")
        );
    }

    #[test]
    fn an_optional_request_field_keeps_the_released_desktop_app_served() {
        // Setup SUT
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct ReleasedRequest {
            text: String,
        }
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct CurrentRequest {
            text: String,
            voice: Option<String>,
        }
        let released = ProtocolSnapshot {
            version: "0.1.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "POST".to_string(),
                path: "/v1/speech".to_string(),
                request: Some(schema::<ReleasedRequest>()),
                answer: None,
            }],
        };
        let current = ProtocolSnapshot {
            version: "0.2.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "POST".to_string(),
                path: "/v1/speech".to_string(),
                request: Some(schema::<CurrentRequest>()),
                answer: None,
            }],
        };

        // Exercise
        let incompatibilities = incompatibilities(&released, &current);

        // Verify
        assert_eq!(incompatibilities, Vec::<String>::new());
    }

    #[test]
    fn a_new_kind_of_answer_breaks_the_released_desktop_app() {
        // Setup SUT
        #[derive(JsonSchema)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum ReleasedAnswer {
            Wait,
            Done { message: String },
        }
        #[derive(JsonSchema)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        #[allow(dead_code)]
        enum CurrentAnswer {
            Wait,
            Done { message: String },
            Pause,
        }
        let released = ProtocolSnapshot {
            version: "0.1.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "GET".to_string(),
                path: "/v1/guidance".to_string(),
                request: None,
                answer: Some(schema::<ReleasedAnswer>()),
            }],
        };
        let current = ProtocolSnapshot {
            version: "0.2.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "GET".to_string(),
                path: "/v1/guidance".to_string(),
                request: None,
                answer: Some(schema::<CurrentAnswer>()),
            }],
        };

        // Exercise
        let incompatibilities = incompatibilities(&released, &current);

        // Verify
        assert_eq!(
            incompatibilities,
            vec![
                r#"GET /v1/guidance: the desktop app may not parse an answer of the server, for example {"kind":"pause"}"#
                    .to_string()
            ]
        );
    }

    #[test]
    fn a_new_answer_field_keeps_the_released_desktop_app_served() {
        // Setup SUT
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct ReleasedAnswer {
            email: String,
        }
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct CurrentAnswer {
            email: String,
            family_size: u32,
        }
        let released = ProtocolSnapshot {
            version: "0.1.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "GET".to_string(),
                path: "/v1/account".to_string(),
                request: None,
                answer: Some(schema::<ReleasedAnswer>()),
            }],
        };
        let current = ProtocolSnapshot {
            version: "0.2.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "GET".to_string(),
                path: "/v1/account".to_string(),
                request: None,
                answer: Some(schema::<CurrentAnswer>()),
            }],
        };

        // Exercise
        let incompatibilities = incompatibilities(&released, &current);

        // Verify
        assert_eq!(incompatibilities, Vec::<String>::new());
    }

    #[test]
    fn a_route_that_is_gone_breaks_the_released_desktop_app() {
        // Setup SUT
        let released = ProtocolSnapshot {
            version: "0.1.0".to_string(),
            routes: vec![DesktopAppRoute {
                method: "POST".to_string(),
                path: "/v1/speech".to_string(),
                request: None,
                answer: None,
            }],
        };
        let current = ProtocolSnapshot { version: "0.2.0".to_string(), routes: Vec::new() };

        // Exercise
        let incompatibilities = incompatibilities(&released, &current);

        // Verify
        assert_eq!(incompatibilities, vec!["POST /v1/speech: the route is gone".to_string()]);
    }
}
