use std::net::TcpStream;

use serde_json::{Value, json};
use tungstenite::Message;

use crate::accept_realtime_socket::accept_realtime_socket;
use crate::http_request::HttpRequest;

/// What OpenAI hears in any audio.
const TRANSCRIBED_TEXT: &str = "I want to scan a document";
/// The item that the committed audio becomes.
const ITEM_ID: &str = "item_fake";

/// Plays the side of OpenAI's Realtime API of one transcription session on
/// `tcp_stream`, whose WebSocket upgrade request is `http_request`, which
/// must carry the client secret that the fake issued: it reads the appended
/// audio until the commit, sends the fixed request as a delta and then as
/// the completed transcript, and closes the session. Gives how many appends
/// carried audio. A commit without audio is an error, so that a desktop app that
/// sends none fails the smoke test.
pub(crate) fn fake_transcription_session(
    tcp_stream: TcpStream,
    http_request: &HttpRequest,
    client_secret: &str,
) -> Result<usize, String> {
    let mut socket = accept_realtime_socket(tcp_stream, http_request, client_secret)?;
    let mut appends = 0;
    loop {
        let text = match socket.read().map_err(|error| error.to_string())? {
            Message::Text(text) => text,
            Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => continue,
            Message::Binary(_) => return Err("a binary message: the Realtime API takes only text".to_string()),
            Message::Close(_) => return Err("the desktop app closed the session before the commit".to_string()),
        };
        let event: Value = serde_json::from_str(text.as_str()).map_err(|error| error.to_string())?;
        match event["type"].as_str() {
            Some("input_audio_buffer.append") if event["audio"].as_str().is_some_and(|audio| !audio.is_empty()) => {
                appends += 1;
            }
            Some("input_audio_buffer.commit") => break,
            _other_event => return Err(format!("an event that a client secret's session does not take: {event}")),
        }
    }
    if appends == 0 {
        return Err("the session was committed without audio".to_string());
    }
    let send_error = |error: tungstenite::Error| format!("cannot send the transcript: {error}");
    for event in [
        json!({ "type": "input_audio_buffer.committed", "item_id": ITEM_ID }),
        json!({ "type": "conversation.item.input_audio_transcription.delta", "item_id": ITEM_ID, "delta": TRANSCRIBED_TEXT }),
        json!({ "type": "conversation.item.input_audio_transcription.completed", "item_id": ITEM_ID, "transcript": TRANSCRIBED_TEXT }),
    ] {
        socket.send(Message::text(event.to_string())).map_err(send_error)?;
    }
    // Reads until the desktop app closes the session, which ends it.
    while socket.read().is_ok() {}
    Ok(appends)
}
