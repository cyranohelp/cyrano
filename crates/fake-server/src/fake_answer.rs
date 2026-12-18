use cyrano_cloud_protocol::{
    Account, EndConversationRequest, ErrorAnswer, ErrorCode, GuidanceRequest, Plan, Route, SpeechStream,
    SpeechStreamRequest, SpeechStreamUsage, TranscriptionStream, TranscriptionStreamRequest, TranscriptionStreamUsage,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::fake_guidance::fake_guidance;
use crate::http_request::HttpRequest;

/// The OAuth token endpoint, which the desktop app calls at the base
/// URL of the sign-in pages.
const TOKEN_PATH: &str = "/oauth2/token";
/// The refresh token of the account that the smoke test stores for the
/// desktop app. The token endpoint refuses any other.
const REFRESH_TOKEN: &str = "fake-refresh-token";
/// The access token that the token endpoint gives, and the routes require.
const ACCESS_TOKEN: &str = "fake-access-token";
/// The ID of every stream that the fake issues, a transcription stream or a
/// speech stream, which a usage report must name.
const STREAM_ID: Uuid = Uuid::from_u128(0x5f0c_2a5e_8b1d_4e7a_9c64_5d2f_1a0b_7e93);
/// The client secret of every session of the Realtime API that the fake
/// issues, which the session's WebSocket must carry.
pub(crate) const CLIENT_SECRET: &str = "ek_fake";

/// The fake server's answer to one request: a status and a JSON body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FakeAnswer {
    pub(crate) status: u16,
    pub(crate) body: String,
}

impl FakeAnswer {
    /// The fixed answer of the route that `http_request` calls, after the
    /// checks that the server makes of the token and of the body. The
    /// streams' URLs are at `realtime_url`, where the fake plays OpenAI's
    /// Realtime API, as the server's are at OpenAI's.
    pub(crate) fn to(http_request: &HttpRequest, realtime_url: &str) -> FakeAnswer {
        if http_request.path == TOKEN_PATH && http_request.method == "POST" {
            return token_answer(&http_request.body);
        }
        let Some(route) = Route::at_path(&http_request.path).filter(|route| {
            // The path alone finds the route: its method must match too.
            route.method() == http_request.method
        }) else {
            return FakeAnswer::error(ErrorCode::NotFound);
        };
        if route.requires_authorization()
            && http_request.authorization.as_deref() != Some(format!("Bearer {ACCESS_TOKEN}").as_str())
        {
            return FakeAnswer::error(ErrorCode::Unauthorized);
        }
        let body = &http_request.body;
        match route {
            Route::Account => FakeAnswer::json(&Account {
                email: "smoke-test@example.com".to_string(),
                plan: Plan::Beta,
                period: "2026-12".to_string(),
                allowance_micro_usd: 5_000_000,
                usage_micro_usd: 0,
            }),
            Route::Guidance => {
                answer_parsed(body, |guidance_request: GuidanceRequest| fake_guidance(&guidance_request))
            }
            Route::EndConversation => match serde_json::from_str::<EndConversationRequest>(body) {
                Ok(_end_conversation_request) => FakeAnswer { status: 204, body: String::new() },
                Err(_) => FakeAnswer::error(ErrorCode::InvalidRequest),
            },
            Route::TranscriptionStreams => {
                answer_parsed(body, |_transcription_stream_request: TranscriptionStreamRequest| TranscriptionStream {
                    url: format!("{realtime_url}?intent=transcription"),
                    client_secret: CLIENT_SECRET.to_string(),
                    id: STREAM_ID,
                })
            }
            Route::TranscriptionStreamUsage => transcription_usage_answer(body),
            Route::SpeechStreams => answer_parsed(body, |_speech_stream_request: SpeechStreamRequest| SpeechStream {
                url: realtime_url.to_string(),
                client_secret: CLIENT_SECRET.to_string(),
                id: STREAM_ID,
            }),
            Route::SpeechStreamUsage => speech_usage_answer(body),
            // The smoke test redeems no invitation, and the desktop app never asks
            // for the server's info.
            Route::RedeemInvitation | Route::Info => FakeAnswer::error(ErrorCode::NotFound),
        }
    }

    /// The server's answer for `error_code`.
    pub(crate) fn error(error_code: ErrorCode) -> FakeAnswer {
        let mut fake_answer = FakeAnswer::json(&ErrorAnswer { error: error_code });
        fake_answer.status = error_code.http_status();
        fake_answer
    }

    fn json(answer: &impl Serialize) -> FakeAnswer {
        FakeAnswer { status: 200, body: serde_json::to_string(answer).expect("the protocol's types always serialize") }
    }
}

/// A new access token for the stored refresh token, as the token endpoint of
/// OAuth 2.0 answers a refresh (RFC 6749, sections 5 and 6).
fn token_answer(form: &str) -> FakeAnswer {
    let fields: Vec<(&str, &str)> = form.split('&').filter_map(|field| field.split_once('=')).collect();
    let refreshes_the_stored_account =
        fields.contains(&("grant_type", "refresh_token")) && fields.contains(&("refresh_token", REFRESH_TOKEN));
    if !refreshes_the_stored_account {
        return FakeAnswer { status: 400, body: serde_json::json!({ "error": "invalid_grant" }).to_string() };
    }
    let token_answer = serde_json::json!({ "access_token": ACCESS_TOKEN, "expires_in": 3600, "token_type": "Bearer" });
    FakeAnswer { status: 200, body: token_answer.to_string() }
}

/// No content for the usage of the transcription stream that the fake
/// issued, of at most the longest stream; the server's error for any other.
fn transcription_usage_answer(body: &str) -> FakeAnswer {
    match serde_json::from_str::<TranscriptionStreamUsage>(body) {
        Ok(transcription_stream_usage)
            if transcription_stream_usage.stream_id == STREAM_ID
                && transcription_stream_usage.seconds <= TranscriptionStream::MAXIMUM_SECONDS =>
        {
            FakeAnswer { status: 204, body: String::new() }
        }
        _invalid_usage => FakeAnswer::error(ErrorCode::InvalidRequest),
    }
}

/// No content for the usage of the speech stream that the fake issued, of at
/// most the longest answer; the server's error for any other.
fn speech_usage_answer(body: &str) -> FakeAnswer {
    match serde_json::from_str::<SpeechStreamUsage>(body) {
        Ok(speech_stream_usage)
            if speech_stream_usage.stream_id == STREAM_ID
                && speech_stream_usage.output_text_tokens + speech_stream_usage.output_audio_tokens
                    <= SpeechStream::MAXIMUM_OUTPUT_TOKENS =>
        {
            FakeAnswer { status: 204, body: String::new() }
        }
        _invalid_usage => FakeAnswer::error(ErrorCode::InvalidRequest),
    }
}

/// `answer` to the request parsed from `body`, or the server's error for an
/// invalid request: the fake checks that the desktop app sends what the protocol
/// says.
fn answer_parsed<Request: DeserializeOwned, Answer: Serialize>(
    body: &str,
    answer: impl FnOnce(Request) -> Answer,
) -> FakeAnswer {
    match serde_json::from_str::<Request>(body) {
        Ok(request) => FakeAnswer::json(&answer(request)),
        Err(_) => FakeAnswer::error(ErrorCode::InvalidRequest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refresh_of_the_stored_account_gives_the_access_token() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/oauth2/token".to_string(),
            authorization: None,
            websocket_key: None,
            body: "grant_type=refresh_token&client_id=client&refresh_token=fake-refresh-token".to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        let token_answer: serde_json::Value = serde_json::from_str(&fake_answer.body).unwrap();
        assert_eq!((fake_answer.status, &token_answer["access_token"]), (200, &serde_json::json!("fake-access-token")));
    }

    #[test]
    fn a_refresh_of_another_refresh_token_is_an_invalid_grant() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/oauth2/token".to_string(),
            authorization: None,
            websocket_key: None,
            body: "grant_type=refresh_token&client_id=client&refresh_token=other".to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 400, body: r#"{"error":"invalid_grant"}"#.to_string() });
    }

    #[test]
    fn the_account_without_the_access_token_is_unauthorized() {
        // Exercise
        let http_request = HttpRequest {
            method: "GET".to_string(),
            path: "/v1/account".to_string(),
            authorization: Some("Bearer other-access-token".to_string()),
            websocket_key: None,
            body: String::new(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 401, body: r#"{"error":"unauthorized"}"#.to_string() });
    }

    #[test]
    fn the_account_with_the_access_token_has_the_beta_plan() {
        // Exercise
        let http_request = HttpRequest {
            method: "GET".to_string(),
            path: "/v1/account".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: String::new(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        let account: Account = serde_json::from_str(&fake_answer.body).unwrap();
        assert_eq!(account.plan, Plan::Beta);
    }

    #[test]
    fn the_end_of_a_conversation_gets_no_content() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/v1/conversations/end".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: r#"{"response_ids":["resp_fake_click","resp_fake_done"]}"#.to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 204, body: String::new() });
    }

    #[test]
    fn a_transcription_stream_request_gets_the_fake_realtime_url() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/v1/transcription-streams".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: r#"{"language":"en"}"#.to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        let transcription_stream: TranscriptionStream = serde_json::from_str(&fake_answer.body).unwrap();
        assert_eq!(transcription_stream.url, "ws://127.0.0.1:8787/realtime?intent=transcription");
    }

    #[test]
    fn the_usage_of_the_issued_stream_gets_no_content() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/v1/transcription-streams/usage".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: r#"{"stream_id":"5f0c2a5e-8b1d-4e7a-9c64-5d2f1a0b7e93","seconds":2}"#.to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 204, body: String::new() });
    }

    #[test]
    fn the_usage_of_another_stream_is_invalid() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/v1/transcription-streams/usage".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: r#"{"stream_id":"3f0c2a5e-8b1d-4e7a-9c64-5d2f1a0b7e93","seconds":2}"#.to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 400, body: r#"{"error":"invalid_request"}"#.to_string() });
    }

    #[test]
    fn a_speech_stream_request_gets_the_fake_realtime_url() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/v1/speech-streams".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: r#"{"language":"en"}"#.to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        let speech_stream: SpeechStream = serde_json::from_str(&fake_answer.body).unwrap();
        assert_eq!(speech_stream.url, "ws://127.0.0.1:8787/realtime");
    }

    #[test]
    fn the_usage_of_the_issued_speech_stream_gets_no_content() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/v1/speech-streams/usage".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: r#"{"stream_id":"5f0c2a5e-8b1d-4e7a-9c64-5d2f1a0b7e93","input_tokens":40,"output_text_tokens":10,"output_audio_tokens":5}"#.to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 204, body: String::new() });
    }

    #[test]
    fn a_request_that_does_not_follow_the_protocol_is_invalid() {
        // Exercise
        let http_request = HttpRequest {
            method: "POST".to_string(),
            path: "/v1/speech-streams".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: r#"{"text":"Click here"}"#.to_string(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 400, body: r#"{"error":"invalid_request"}"#.to_string() });
    }

    #[test]
    fn a_route_called_with_the_wrong_method_is_not_found() {
        // Exercise
        let http_request = HttpRequest {
            method: "GET".to_string(),
            path: "/v1/guidance".to_string(),
            authorization: Some("Bearer fake-access-token".to_string()),
            websocket_key: None,
            body: String::new(),
        };
        let fake_answer = FakeAnswer::to(&http_request, "ws://127.0.0.1:8787/realtime");

        // Verify
        assert_eq!(fake_answer, FakeAnswer { status: 404, body: r#"{"error":"not_found"}"#.to_string() });
    }
}
