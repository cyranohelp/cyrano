use std::net::TcpStream;

use serde_json::{Value, json};
use tungstenite::Message;

use crate::accept_realtime_socket::accept_realtime_socket;
use crate::http_request::HttpRequest;

/// A moment of silence, as mono signed 16-bit little-endian PCM in base64.
const SILENT_PCM16_BASE64: &str = "AAAAAAAAAAA=";

/// Plays the side of OpenAI's Realtime API of one session that reads a text
/// aloud on `tcp_stream`, whose WebSocket upgrade request is `http_request`,
/// which must carry the client secret that the fake issued: it reads the
/// session's configuration and the answer's request, whose text it gives,
/// sends the answer's start, a moment of silence and its end with its tokens, and
/// closes the session. A request without text is an error, so that a desktop app
/// that sends none fails the smoke test.
pub(crate) fn fake_speech_session(
    tcp_stream: TcpStream,
    http_request: &HttpRequest,
    client_secret: &str,
) -> Result<String, String> {
    let mut socket = accept_realtime_socket(tcp_stream, http_request, client_secret)?;
    let text = loop {
        let text = match socket.read().map_err(|error| error.to_string())? {
            Message::Text(text) => text,
            Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => continue,
            Message::Binary(_) => return Err("a binary message: the Realtime API takes only text".to_string()),
            Message::Close(_) => {
                return Err("the desktop app closed the session before asking for an answer".to_string());
            }
        };
        let event: Value = serde_json::from_str(text.as_str()).map_err(|error| error.to_string())?;
        match event["type"].as_str() {
            Some("session.update") if event["session"]["type"] == "realtime" => {}
            Some("response.create") => {
                let text = event["response"]["input"][0]["content"][0]["text"].as_str().unwrap_or_default();
                if text.is_empty() {
                    return Err("the answer's request has no text".to_string());
                }
                break text.to_string();
            }
            _other_event => return Err(format!("an event that a speech session does not take: {event}")),
        }
    };
    let send_error = |error: tungstenite::Error| format!("cannot send the answer: {error}");
    for event in [
        json!({ "type": "response.created", "response": { "id": "resp_fake_speech", "status": "in_progress" } }),
        json!({ "type": "response.output_audio.delta", "delta": SILENT_PCM16_BASE64 }),
        json!({
            "type": "response.done",
            "response": {
                "status": "completed",
                "usage": { "input_tokens": 40, "output_token_details": { "text_tokens": 10, "audio_tokens": 5 } }
            }
        }),
    ] {
        socket.send(Message::text(event.to_string())).map_err(send_error)?;
    }
    // Reads until the desktop app closes the session, which ends it; a cancel of
    // the answer that has ended changes nothing.
    while socket.read().is_ok() {}
    Ok(text)
}
