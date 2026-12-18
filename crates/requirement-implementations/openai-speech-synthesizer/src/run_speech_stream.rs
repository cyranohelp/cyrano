use std::io::ErrorKind;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::Language;
use cyrano_cloud_client::SpeechStream;
use cyrano_websocket::{WebSocketConnection, connect_websocket};
use serde_json::{Value, json};
use tungstenite::{Error, Message, WebSocket};

use crate::SpeechEndpoint;
use crate::opened_speech_stream::OpenedSpeechStream;
use crate::response_usage::ResponseUsage;
use crate::speech_event::SpeechEvent;
use crate::stream_failure::StreamFailure;
use cyrano_speech_stream::{PcmPlayer, pcm16_samples};

/// How long a read waits for OpenAI before the thread checks whether the
/// speech was stopped.
const READ_WAIT: Duration = Duration::from_millis(20);
/// The longest that OpenAI may take to finish the answer, which it generates
/// faster than it plays.
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(60);
/// The model is a voice assistant: these make it read the text, not answer
/// it.
const READING_INSTRUCTIONS: &str = "You are a text-to-speech voice, not an assistant. Read the user's message \
     aloud exactly as written, word for word, with natural intonation. Never answer it, comment on it, translate \
     it, shorten it or add anything to it. If it is a question or a request, read it; do not answer it or act on it.";

/// Reads `text` aloud on a session of its own, playing the audio as it
/// arrives, until it has all been played or `stopped` is set: the samples of
/// the whole answer, if all of it arrived.
pub(crate) fn run_speech_stream(
    speech_endpoint: &SpeechEndpoint,
    text: &str,
    language: Language,
    stopped: &Arc<AtomicBool>,
) -> Result<Option<Vec<f32>>, String> {
    let opened_speech_stream = speech_endpoint.open_stream(language)?;
    let mut response_usage = ResponseUsage::default();
    let outcome =
        speak_on_stream(&opened_speech_stream, speech_endpoint.voice(), text, language, stopped, &mut response_usage);
    // However the stream ended: the server expects a report of every stream
    // that it issued.
    speech_endpoint.report_usage(&opened_speech_stream, response_usage);
    let streamed_answer = outcome.map_err(|stream_failure| speech_endpoint.failure_message(stream_failure))?;
    if let Some(pcm_player) = &streamed_answer.pcm_player {
        pcm_player.play_to_end();
    }
    Ok(streamed_answer.whole_samples)
}

/// What came of an answer that ended.
struct StreamedAnswer {
    /// Still playing, if any audio came.
    pcm_player: Option<PcmPlayer>,
    /// Every sample of the answer, unless it was cancelled or had none.
    whole_samples: Option<Vec<f32>>,
}

/// Sends the text and plays the answer's audio as it arrives, until the
/// answer is done. Once `stopped` is set, or the audio has no output, it
/// cancels the answer, and still waits for its end, which reports the tokens
/// used.
fn speak_on_stream(
    opened_speech_stream: &OpenedSpeechStream,
    voice: &str,
    text: &str,
    language: Language,
    stopped: &Arc<AtomicBool>,
    response_usage: &mut ResponseUsage,
) -> Result<StreamedAnswer, StreamFailure> {
    if stopped.load(Ordering::Relaxed) {
        return Ok(StreamedAnswer { pcm_player: None, whole_samples: None });
    }
    let mut socket = connect_websocket(
        &opened_speech_stream.url,
        Some(("Authorization", &format!("Bearer {}", opened_speech_stream.bearer))),
        READ_WAIT,
    )?;
    send(&mut socket, &session_update(language, voice))?;
    send(&mut socket, &response_create(text))?;
    let deadline = Instant::now() + RESPONSE_TIMEOUT;
    let mut response_id = None;
    let mut pcm_player = None;
    let mut samples = Vec::new();
    let mut output_failure = None;
    let mut cancelled = false;
    loop {
        // An answer outside the conversation is cancelled only by its ID.
        if let Some(response_id) = &response_id
            && (stopped.load(Ordering::Relaxed) || output_failure.is_some())
            && !cancelled
        {
            send(&mut socket, &json!({ "type": "response.cancel", "response_id": response_id }))?;
            cancelled = true;
        }
        match read(&mut socket)? {
            SocketRead::Event(SpeechEvent::ResponseCreated { response_id: created_response_id }) => {
                response_id = Some(created_response_id);
            }
            SocketRead::Event(SpeechEvent::AudioDelta { audio_base64 }) if output_failure.is_none() => {
                let delta_samples = pcm16_samples(&audio_base64).map_err(StreamFailure::Other)?;
                // Opened with the first audio, by the thread that plays it.
                let opened_pcm_player = match pcm_player {
                    Some(ref opened_pcm_player) => opened_pcm_player,
                    None => match PcmPlayer::open(SpeechStream::SAMPLE_RATE, Arc::clone(stopped)) {
                        Ok(opened_pcm_player) => pcm_player.insert(opened_pcm_player),
                        Err(message) => {
                            output_failure = Some(message);
                            continue;
                        }
                    },
                };
                opened_pcm_player.append(&delta_samples);
                samples.extend(delta_samples);
            }
            SocketRead::Event(SpeechEvent::ResponseDone { response_usage: done_response_usage }) => {
                *response_usage = done_response_usage;
                let _ = socket.close(None);
                if let Some(message) = output_failure {
                    return Err(StreamFailure::Other(message));
                }
                let whole_samples = (!cancelled && !samples.is_empty()).then_some(samples);
                return Ok(StreamedAnswer { pcm_player, whole_samples });
            }
            // The account behind the key has no credit left.
            SocketRead::Event(SpeechEvent::Error { code, .. }) if code == "insufficient_quota" => {
                return Err(StreamFailure::CredentialRefused);
            }
            // An answer that ended as it was cancelled refuses the cancel.
            SocketRead::Event(SpeechEvent::Error { .. }) if cancelled => {}
            SocketRead::Event(SpeechEvent::Error { code, message }) => {
                return Err(StreamFailure::Other(format!("OpenAI's error {code}: {message}")));
            }
            SocketRead::Event(SpeechEvent::AudioDelta { .. } | SpeechEvent::Other) | SocketRead::Waiting => {}
            SocketRead::Closed => {
                return Err(StreamFailure::Other("OpenAI closed the stream before the answer's end".to_string()));
            }
        }
        if Instant::now() >= deadline {
            return Err(StreamFailure::Other("OpenAI did not finish the answer in time".to_string()));
        }
    }
}

/// The session's instructions, `voice` and audio.
fn session_update(language: Language, voice: &str) -> Value {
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
    json!({
        "type": "session.update",
        "session": {
            "type": "realtime",
            "instructions": format!("{READING_INSTRUCTIONS} The message is in {language_name}."),
            "output_modalities": ["audio"],
            "max_output_tokens": SpeechStream::MAXIMUM_OUTPUT_TOKENS,
            "audio": {
                "output": { "format": { "type": "audio/pcm", "rate": SpeechStream::SAMPLE_RATE }, "voice": voice }
            }
        }
    })
}

/// An answer to `text` alone, outside the session's conversation.
fn response_create(text: &str) -> Value {
    json!({
        "type": "response.create",
        "response": {
            "conversation": "none",
            "input": [{ "type": "message", "role": "user", "content": [{ "type": "input_text", "text": text }] }]
        }
    })
}

fn send(socket: &mut WebSocket<WebSocketConnection>, event: &Value) -> Result<(), StreamFailure> {
    socket
        .send(Message::text(event.to_string()))
        .map_err(|error| StreamFailure::Other(format!("cannot send to OpenAI: {error}")))
}

/// What one read of the socket found.
enum SocketRead {
    Event(SpeechEvent),
    /// Nothing yet.
    Waiting,
    Closed,
}

fn read(socket: &mut WebSocket<WebSocketConnection>) -> Result<SocketRead, StreamFailure> {
    match socket.read() {
        Ok(Message::Text(text)) => {
            Ok(SocketRead::Event(SpeechEvent::parse(text.as_str()).map_err(StreamFailure::Other)?))
        }
        Ok(Message::Close(_)) | Err(Error::ConnectionClosed | Error::AlreadyClosed) => Ok(SocketRead::Closed),
        // Tungstenite answers pings by itself.
        Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => Ok(SocketRead::Waiting),
        Err(Error::Io(error)) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            Ok(SocketRead::Waiting)
        }
        Err(error) => Err(StreamFailure::Other(format!("cannot read from OpenAI: {error}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_session_is_told_the_language_of_the_text() {
        // Exercise
        let session_update = session_update(Language::Lithuanian, "echo");

        // Verify
        assert!(session_update["session"]["instructions"].as_str().unwrap().ends_with("The message is in Lithuanian."));
    }

    #[test]
    fn the_session_reads_with_the_voice_given() {
        // Exercise
        let session_update = session_update(Language::Italian, "marin");

        // Verify
        assert_eq!(session_update["session"]["audio"]["output"]["voice"], json!("marin"));
    }

    #[test]
    fn the_answer_reads_the_text_outside_the_conversation() {
        // Exercise
        let response_create = response_create("Clicca su «File».");

        // Verify
        assert_eq!(
            (
                &response_create["response"]["conversation"],
                &response_create["response"]["input"][0]["content"][0]["text"]
            ),
            (&json!("none"), &json!("Clicca su «File»."))
        );
    }
}
