use std::io::ErrorKind;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cyrano_ai_support_session::{Language, RequirementError};
use cyrano_transcription_stream::{AudioInput, TranscriptionChannel};
use cyrano_websocket::{WebSocketConnection, WebSocketUrl, connect_websocket};
use serde_json::{Value, json};
use tungstenite::protocol::CloseFrame;
use tungstenite::{Error, Message, WebSocket};

use crate::heard_speech::HeardSpeech;
use crate::live_message::LiveMessage;
use crate::stream_failure::StreamFailure;

/// The rate of the audio that the Live API takes.
pub(crate) const SAMPLE_RATE: u32 = 16_000;
/// Gemini's Live API's WebSocket.
const LIVE_URL: &str = "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";
/// How long a read waits for Gemini before the thread sends the audio
/// recorded meanwhile.
const READ_WAIT: Duration = Duration::from_millis(20);
/// The least audio worth transcribing: 100 milliseconds.
const MINIMUM_STREAMED_BYTES: usize = SAMPLE_RATE as usize / 10 * 2;
/// How long Gemini may take to set the session up, and then to give the
/// final transcript once the audio has ended.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);

/// Runs one transcription stream on the calling thread, from opening the
/// Live API session until Gemini gives the final transcript: empty when
/// the AI support session abandoned the stream or it carried too little audio.
pub(crate) fn run_transcription_stream(
    provider_key: &str,
    transcription_model: &str,
    transcription_channel: &mut TranscriptionChannel,
) -> Result<String, RequirementError> {
    stream_to_gemini(provider_key, transcription_model, transcription_channel).map_err(|stream_failure| {
        match stream_failure {
            StreamFailure::CredentialRefused => RequirementError::ProviderKeyRefused,
            StreamFailure::Other(message) => RequirementError::new(message),
        }
    })
}

/// Streams the audio to Gemini as one turn, until its final transcript.
fn stream_to_gemini(
    provider_key: &str,
    transcription_model: &str,
    transcription_channel: &mut TranscriptionChannel,
) -> Result<String, StreamFailure> {
    let live_url = WebSocketUrl::try_from(LIVE_URL).map_err(StreamFailure::Other)?;
    let mut socket = connect_websocket(&live_url, Some(("x-goog-api-key", provider_key)), READ_WAIT)?;
    send(&mut socket, &setup(transcription_model))?;
    let mut heard_speech = HeardSpeech::default();
    let setup_deadline = Instant::now() + ANSWER_TIMEOUT;
    while read_available(&mut socket, &mut heard_speech, transcription_channel)? != SocketState::SetUp {
        if Instant::now() >= setup_deadline {
            return Err(StreamFailure::Other("Gemini did not set the transcription up in time".to_string()));
        }
    }
    // The desktop app marks the turn itself, as it knows when the user has
    // finished speaking.
    send(&mut socket, &json!({ "realtimeInput": { "activityStart": {} } }))?;
    let mut streamed_bytes = 0;
    loop {
        match transcription_channel.receive_audio() {
            AudioInput::Chunk(chunk) => {
                let audio = json!({ "realtimeInput": {
                    "audio": { "data": STANDARD.encode(&chunk), "mimeType": format!("audio/pcm;rate={SAMPLE_RATE}") }
                } });
                send(&mut socket, &audio)?;
                streamed_bytes += chunk.len();
            }
            AudioInput::Waiting => {
                if read_available(&mut socket, &mut heard_speech, transcription_channel)? == SocketState::Closed {
                    return Err(StreamFailure::Other("Gemini closed the stream while the user spoke".to_string()));
                }
            }
            AudioInput::Ended if streamed_bytes < MINIMUM_STREAMED_BYTES => {
                let _ = socket.close(None);
                return Ok(String::new());
            }
            AudioInput::Ended => {
                send(&mut socket, &json!({ "realtimeInput": { "activityEnd": {} } }))?;
                heard_speech.end_activity();
                break;
            }
            AudioInput::Abandoned => {
                let _ = socket.close(None);
                return Ok(String::new());
            }
        }
    }
    let deadline = Instant::now() + ANSWER_TIMEOUT;
    loop {
        let socket_state = read_available(&mut socket, &mut heard_speech, transcription_channel)?;
        if heard_speech.is_complete() {
            let _ = socket.close(None);
            return Ok(heard_speech.final_transcript());
        }
        if socket_state == SocketState::Closed {
            return Err(StreamFailure::Other("Gemini closed the stream before the final transcript".to_string()));
        }
        if Instant::now() >= deadline {
            return Err(StreamFailure::Other("Gemini gave no final transcript in time".to_string()));
        }
    }
}

/// The session's model and transcription, with the turn marked by the
/// desktop app rather than detected. The Live API names the model with the
/// `models/` prefix. Gemini detects the speech's language among the desktop
/// app's. The transcription's mode stays Gemini's default, verbatim, whose
/// final transcriptions are each a segment's piece to append; the smart mode
/// would give the whole transcript each time instead.
fn setup(transcription_model: &str) -> Value {
    let language_codes: Vec<&str> = Language::ALL.into_iter().map(language_code).collect();
    json!({ "setup": {
        "model": format!("models/{transcription_model}"),
        "generationConfig": { "responseModalities": ["TEXT"] },
        "inputAudioTranscription": { "languageCodes": language_codes },
        "realtimeInputConfig": { "automaticActivityDetection": { "disabled": true } }
    } })
}

/// The BCP-47 code by which the Live API knows `language`, as spoken where
/// the desktop app's text is written: European Portuguese, not Brazilian.
fn language_code(language: Language) -> &'static str {
    match language {
        Language::Italian => "it-IT",
        Language::English => "en-US",
        Language::Lithuanian => "lt-LT",
        // The documentation's table of Live 1's languages lists only es-419
        // and es-US, but its own example asks for es-ES, Spain's, which the
        // desktop app's Spanish is.
        Language::Spanish => "es-ES",
        Language::French => "fr-FR",
        Language::German => "de-DE",
        Language::Portuguese => "pt-PT",
        Language::Polish => "pl-PL",
    }
}

fn send(socket: &mut WebSocket<WebSocketConnection>, message: &Value) -> Result<(), StreamFailure> {
    socket
        .send(Message::text(message.to_string()))
        .map_err(|error| StreamFailure::Other(format!("cannot send to Gemini: {error}")))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SocketState {
    Open,
    /// The session's setup has just completed.
    SetUp,
    Closed,
}

/// Reads every message that Gemini has sent, until none is waiting or the
/// setup completes, and publishes what it heard. Gemini sends its messages
/// as binary frames of JSON.
fn read_available(
    socket: &mut WebSocket<WebSocketConnection>,
    heard_speech: &mut HeardSpeech,
    transcription_channel: &TranscriptionChannel,
) -> Result<SocketState, StreamFailure> {
    loop {
        let text = match socket.read() {
            Ok(Message::Text(text)) => text.to_string(),
            Ok(Message::Binary(bytes)) => String::from_utf8_lossy(&bytes).into_owned(),
            Ok(Message::Close(close_frame)) => return Err(closed_stream_failure(close_frame)),
            // Tungstenite answers pings by itself.
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => continue,
            Err(Error::Io(error)) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Ok(SocketState::Open);
            }
            Err(Error::ConnectionClosed | Error::AlreadyClosed) => return Ok(SocketState::Closed),
            Err(error) => return Err(StreamFailure::Other(format!("cannot read from Gemini: {error}"))),
        };
        match LiveMessage::parse(&text).map_err(StreamFailure::Other)? {
            LiveMessage::SetupComplete => return Ok(SocketState::SetUp),
            // A segment's last interim transcription may come with its
            // final one, which replaces it, and the turn's completion after
            // both.
            LiveMessage::ServerContent { interim_transcription, final_transcription, turn_complete } => {
                if let Some(text) = interim_transcription {
                    heard_speech.hear_interim(text);
                }
                if let Some(text) = final_transcription {
                    heard_speech.hear_final(&text);
                }
                if turn_complete {
                    heard_speech.hear_turn_complete();
                }
            }
            LiveMessage::Other => continue,
        }
        transcription_channel.publish_transcript(heard_speech.transcript());
    }
}

/// Why Gemini closed the stream. It closes with code 1007 when it refuses
/// the key, and says so in the reason.
fn closed_stream_failure(close_frame: Option<CloseFrame>) -> StreamFailure {
    match close_frame {
        Some(close_frame) if u16::from(close_frame.code) == 1007 && close_frame.reason.contains("API key") => {
            StreamFailure::CredentialRefused
        }
        Some(close_frame) => StreamFailure::Other(format!(
            "Gemini closed the stream with code {}: {}",
            u16::from(close_frame.code),
            close_frame.reason
        )),
        None => StreamFailure::Other("Gemini closed the stream".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_names_the_model_with_the_live_apis_prefix() {
        // Exercise
        let setup = setup("gemini-transcribe-live-1");

        // Verify
        assert_eq!(setup["setup"]["model"], "models/gemini-transcribe-live-1");
    }

    #[test]
    fn the_setup_offers_every_language_of_the_desktop_app() {
        // Exercise
        let setup = setup("gemini-transcribe-live-1");

        // Verify
        assert_eq!(
            setup["setup"]["inputAudioTranscription"]["languageCodes"],
            json!(["it-IT", "en-US", "lt-LT", "es-ES", "fr-FR", "de-DE", "pt-PT", "pl-PL"])
        );
    }
}
