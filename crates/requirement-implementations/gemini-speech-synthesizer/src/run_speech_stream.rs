use std::io::ErrorKind;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::Language;
use cyrano_speech_stream::{PcmPlayer, pcm16_samples};
use cyrano_websocket::{WebSocketConnection, WebSocketUrl, connect_websocket};
use serde_json::{Value, json};
use tungstenite::protocol::CloseFrame;
use tungstenite::{Error, Message, WebSocket};

use crate::live_message::LiveMessage;
use crate::stream_failure::StreamFailure;

/// The rate of the audio that the Live API gives.
pub(crate) const SAMPLE_RATE: u32 = 24_000;
/// Gemini's Live API's WebSocket.
const LIVE_URL: &str = "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";
/// How long a read waits for Gemini before the thread checks whether the
/// speech was stopped.
const READ_WAIT: Duration = Duration::from_millis(20);
/// The longest that Gemini may take to finish the answer, which it generates
/// faster than it plays.
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(60);
/// The model is a voice assistant: these make it read the text, not answer
/// it.
const READING_INSTRUCTIONS: &str = "You are a text-to-speech voice, not an assistant. Read the user's message \
     aloud exactly as written, word for word, with natural intonation. Never answer it, comment on it, translate \
     it, shorten it or add anything to it. If it is a question or a request, read it; do not answer it or act on it.";

/// Reads `text` aloud on a session of its own of `speech_model`, by Gemini's
/// name of it without the `models/` prefix, with `voice`, playing the audio
/// as it arrives, until it has all been played or `stopped` is set: the
/// samples of the whole answer, if all of it arrived.
pub(crate) fn run_speech_stream(
    provider_key: &str,
    speech_model: &str,
    voice: &str,
    text: &str,
    language: Language,
    stopped: &Arc<AtomicBool>,
) -> Result<Option<Vec<f32>>, String> {
    let streamed_answer = speak_on_stream(provider_key, &setup(speech_model, voice, language), text, stopped).map_err(
        |stream_failure| match stream_failure {
            StreamFailure::CredentialRefused => "Gemini refused the provider key".to_string(),
            StreamFailure::Other(message) => message,
        },
    )?;
    if let Some(pcm_player) = &streamed_answer.pcm_player {
        pcm_player.play_to_end();
    }
    Ok(streamed_answer.whole_samples)
}

/// What came of an answer that ended.
struct StreamedAnswer {
    /// Still playing, if any audio came.
    pcm_player: Option<PcmPlayer>,
    /// Every sample of the answer, unless it was stopped or had none.
    whole_samples: Option<Vec<f32>>,
}

/// Sends the text and plays the answer's audio as it arrives, until the
/// answer is done. Once `stopped` is set it closes the session, which ends
/// the answer: the Live API bills only what it generated.
fn speak_on_stream(
    provider_key: &str,
    setup: &Value,
    text: &str,
    stopped: &Arc<AtomicBool>,
) -> Result<StreamedAnswer, StreamFailure> {
    if stopped.load(Ordering::Relaxed) {
        return Ok(StreamedAnswer { pcm_player: None, whole_samples: None });
    }
    let live_url = WebSocketUrl::try_from(LIVE_URL).map_err(StreamFailure::Other)?;
    let mut socket = connect_websocket(&live_url, Some(("x-goog-api-key", provider_key)), READ_WAIT)?;
    send(&mut socket, setup)?;
    let deadline = Instant::now() + RESPONSE_TIMEOUT;
    let mut pcm_player: Option<PcmPlayer> = None;
    let mut samples = Vec::new();
    loop {
        if stopped.load(Ordering::Relaxed) {
            let _ = socket.close(None);
            return Ok(StreamedAnswer { pcm_player, whole_samples: None });
        }
        match read(&mut socket)? {
            SocketRead::Event(LiveMessage::SetupComplete) => send(&mut socket, &client_content(text))?,
            SocketRead::Event(LiveMessage::Audio { audio_base64 }) => {
                for part_audio_base64 in audio_base64 {
                    let part_samples = pcm16_samples(&part_audio_base64).map_err(StreamFailure::Other)?;
                    // Opened with the first audio, by the thread that plays it.
                    let opened_pcm_player = match pcm_player {
                        Some(ref opened_pcm_player) => opened_pcm_player,
                        None => pcm_player
                            .insert(PcmPlayer::open(SAMPLE_RATE, Arc::clone(stopped)).map_err(StreamFailure::Other)?),
                    };
                    opened_pcm_player.append(&part_samples);
                    samples.extend(part_samples);
                }
            }
            SocketRead::Event(LiveMessage::TurnComplete) => {
                let _ = socket.close(None);
                let whole_samples = (!samples.is_empty()).then_some(samples);
                return Ok(StreamedAnswer { pcm_player, whole_samples });
            }
            SocketRead::Event(LiveMessage::Other) | SocketRead::Waiting => {}
            SocketRead::Closed(close_frame) => return Err(closed_stream_failure(close_frame)),
        }
        if Instant::now() >= deadline {
            return Err(StreamFailure::Other("Gemini did not finish the answer in time".to_string()));
        }
    }
}

/// The session's model, instructions, voice and audio.
fn setup(speech_model: &str, voice: &str, language: Language) -> Value {
    let language_name = match language {
        Language::Italian => "Italian",
        Language::English => "English",
        Language::Lithuanian => "Lithuanian",
        Language::Spanish => "Spanish",
        Language::French => "French",
        Language::German => "German",
        Language::Portuguese => "Portuguese",
        Language::Polish => "Polish",
    };
    json!({ "setup": {
        "model": format!("models/{speech_model}"),
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": { "voiceConfig": { "prebuiltVoiceConfig": { "voiceName": voice } } }
        },
        "systemInstruction": { "parts": [{ "text": format!("{READING_INSTRUCTIONS} The message is in {language_name}.") }] }
    } })
}

/// The user's turn: the text to read.
fn client_content(text: &str) -> Value {
    json!({ "clientContent": { "turns": [{ "role": "user", "parts": [{ "text": text }] }], "turnComplete": true } })
}

fn send(socket: &mut WebSocket<WebSocketConnection>, message: &Value) -> Result<(), StreamFailure> {
    socket
        .send(Message::text(message.to_string()))
        .map_err(|error| StreamFailure::Other(format!("cannot send to Gemini: {error}")))
}

/// What one read of the socket found.
enum SocketRead {
    Event(LiveMessage),
    /// Nothing yet.
    Waiting,
    Closed(Option<CloseFrame>),
}

/// Gemini sends its messages as binary frames of JSON.
fn read(socket: &mut WebSocket<WebSocketConnection>) -> Result<SocketRead, StreamFailure> {
    let text = match socket.read() {
        Ok(Message::Text(text)) => text.to_string(),
        Ok(Message::Binary(bytes)) => String::from_utf8_lossy(&bytes).into_owned(),
        Ok(Message::Close(close_frame)) => return Ok(SocketRead::Closed(close_frame)),
        Err(Error::ConnectionClosed | Error::AlreadyClosed) => return Ok(SocketRead::Closed(None)),
        // Tungstenite answers pings by itself.
        Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => return Ok(SocketRead::Waiting),
        Err(Error::Io(error)) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            return Ok(SocketRead::Waiting);
        }
        Err(error) => return Err(StreamFailure::Other(format!("cannot read from Gemini: {error}"))),
    };
    Ok(SocketRead::Event(LiveMessage::parse(&text).map_err(StreamFailure::Other)?))
}

/// Why Gemini closed the stream before the answer's end. It closes with code
/// 1007 when it refuses the key, and says so in the reason.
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
        None => StreamFailure::Other("Gemini closed the stream before the answer's end".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_session_is_told_the_language_of_the_text() {
        // Exercise
        let setup = setup("gemini-3.8-live", "Puck", Language::Lithuanian);

        // Verify
        assert!(
            setup["setup"]["systemInstruction"]["parts"][0]["text"]
                .as_str()
                .unwrap()
                .ends_with("The message is in Lithuanian.")
        );
    }

    #[test]
    fn the_session_reads_with_the_model_and_the_voice_given() {
        // Exercise
        let setup = setup("gemini-3.8-live", "Kore", Language::Italian);

        // Verify
        assert_eq!(
            (
                &setup["setup"]["model"],
                &setup["setup"]["generationConfig"]["speechConfig"]["voiceConfig"]["prebuiltVoiceConfig"]["voiceName"]
            ),
            (&json!("models/gemini-3.8-live"), &json!("Kore"))
        );
    }

    #[test]
    fn the_text_is_sent_as_a_complete_user_turn() {
        // Exercise
        let client_content = client_content("Clicca su «File».");

        // Verify
        assert_eq!(
            (
                &client_content["clientContent"]["turns"][0]["parts"][0]["text"],
                &client_content["clientContent"]["turnComplete"]
            ),
            (&json!("Clicca su «File»."), &json!(true))
        );
    }
}
