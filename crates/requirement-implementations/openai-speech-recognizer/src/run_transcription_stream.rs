use std::io::ErrorKind;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cyrano_ai_support_session::RequirementError;
use cyrano_cloud_client::TranscriptionStream;
use cyrano_transcription_stream::{AudioInput, TranscriptionChannel};
use cyrano_websocket::{WebSocketConnection, connect_websocket};
use serde_json::json;
use tungstenite::{Error, Message, WebSocket};

use crate::TranscriptionEndpoint;
use crate::heard_speech::HeardSpeech;
use crate::opened_stream::OpenedStream;
use crate::realtime_event::RealtimeEvent;
use crate::stream_failure::StreamFailure;

/// How long a read waits for OpenAI before the thread sends the audio
/// recorded meanwhile.
const READ_WAIT: Duration = Duration::from_millis(20);
/// The least audio that OpenAI transcribes: 100 milliseconds. Committing less
/// is an error.
const MINIMUM_COMMITTED_BYTES: usize = TranscriptionStream::SAMPLE_RATE as usize / 10 * 2;
/// The most audio one stream carries, as the protocol allows.
const MAXIMUM_BYTES: usize = (TranscriptionStream::MAXIMUM_SECONDS * TranscriptionStream::SAMPLE_RATE * 2) as usize;
/// How long OpenAI may take to give the final transcript once the audio has
/// ended.
const FINAL_TRANSCRIPT_TIMEOUT: Duration = Duration::from_secs(10);

/// Runs one transcription stream on the calling thread, from opening the
/// Realtime session until OpenAI gives the final transcript: empty when
/// the AI support session abandoned the stream or it carried too little audio.
pub(crate) fn run_transcription_stream(
    transcription_endpoint: &TranscriptionEndpoint,
    transcription_channel: &mut TranscriptionChannel,
) -> Result<String, RequirementError> {
    let opened_stream = transcription_endpoint.open_stream()?;
    let mut streamed_bytes = 0;
    let outcome = stream_to_openai(&opened_stream, transcription_channel, &mut streamed_bytes);
    // However the stream ended, and even if it carried no audio: the server
    // expects a report of every stream that it issued.
    transcription_endpoint.report_usage(&opened_stream, streamed_bytes);
    outcome.map_err(|stream_failure| transcription_endpoint.requirement_error(stream_failure))
}

/// Streams the audio to OpenAI, until the final transcript.
fn stream_to_openai(
    opened_stream: &OpenedStream,
    transcription_channel: &mut TranscriptionChannel,
    streamed_bytes: &mut usize,
) -> Result<String, StreamFailure> {
    let mut socket = connect_websocket(
        &opened_stream.url,
        Some(("Authorization", &format!("Bearer {}", opened_stream.bearer))),
        READ_WAIT,
    )?;
    if let Some(session_update) = &opened_stream.session_update {
        send(&mut socket, session_update.to_string())?;
    }
    let mut heard_speech = HeardSpeech::default();
    loop {
        match transcription_channel.receive_audio() {
            AudioInput::Chunk(chunk) => {
                // Audio past the longest stream is dropped: the AI support session stops
                // listening by then.
                let allowed_bytes = chunk.len().min(MAXIMUM_BYTES - *streamed_bytes);
                if allowed_bytes > 0 {
                    let append = json!({
                        "type": "input_audio_buffer.append",
                        "audio": STANDARD.encode(&chunk[..allowed_bytes])
                    });
                    send(&mut socket, append.to_string())?;
                    *streamed_bytes += allowed_bytes;
                }
            }
            AudioInput::Waiting => {
                if read_available(&mut socket, &mut heard_speech, transcription_channel)? == SocketState::Closed {
                    return Err(StreamFailure::Other("OpenAI closed the stream while the user spoke".to_string()));
                }
            }
            AudioInput::Ended if *streamed_bytes < MINIMUM_COMMITTED_BYTES => {
                let _ = socket.close(None);
                return Ok(String::new());
            }
            AudioInput::Ended => {
                send(&mut socket, json!({ "type": "input_audio_buffer.commit" }).to_string())?;
                break;
            }
            AudioInput::Abandoned => {
                let _ = socket.close(None);
                return Ok(String::new());
            }
        }
    }
    let deadline = Instant::now() + FINAL_TRANSCRIPT_TIMEOUT;
    loop {
        let socket_state = read_available(&mut socket, &mut heard_speech, transcription_channel)?;
        if heard_speech.is_committed_item_completed() {
            let _ = socket.close(None);
            return Ok(heard_speech.final_transcript());
        }
        if socket_state == SocketState::Closed {
            return Err(StreamFailure::Other("OpenAI closed the stream before the final transcript".to_string()));
        }
        if Instant::now() >= deadline {
            return Err(StreamFailure::Other("OpenAI gave no final transcript in time".to_string()));
        }
    }
}

fn send(socket: &mut WebSocket<WebSocketConnection>, event: String) -> Result<(), StreamFailure> {
    socket.send(Message::text(event)).map_err(|error| StreamFailure::Other(format!("cannot send to OpenAI: {error}")))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SocketState {
    Open,
    Closed,
}

/// Reads every event that OpenAI has sent, until none is waiting, and
/// publishes what it heard.
fn read_available(
    socket: &mut WebSocket<WebSocketConnection>,
    heard_speech: &mut HeardSpeech,
    transcription_channel: &TranscriptionChannel,
) -> Result<SocketState, StreamFailure> {
    loop {
        match socket.read() {
            Ok(Message::Text(text)) => {
                let realtime_event = RealtimeEvent::parse(text.as_str()).map_err(StreamFailure::Other)?;
                hear(realtime_event, heard_speech)?;
                transcription_channel.publish_transcript(heard_speech.transcript());
            }
            Ok(Message::Close(_)) => return Ok(SocketState::Closed),
            // Tungstenite answers pings by itself.
            Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {}
            Err(Error::Io(error)) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Ok(SocketState::Open);
            }
            Err(Error::ConnectionClosed | Error::AlreadyClosed) => return Ok(SocketState::Closed),
            Err(error) => return Err(StreamFailure::Other(format!("cannot read from OpenAI: {error}"))),
        }
    }
}

/// Applies an event; a failure or an error ends the stream.
fn hear(realtime_event: RealtimeEvent, heard_speech: &mut HeardSpeech) -> Result<(), StreamFailure> {
    match realtime_event {
        RealtimeEvent::Delta { item_id, delta } => heard_speech.hear_delta(&item_id, &delta),
        RealtimeEvent::Completed { item_id, transcript } => heard_speech.hear_completed(&item_id, &transcript),
        RealtimeEvent::Committed { item_id } => heard_speech.committed_item_id = Some(item_id),
        RealtimeEvent::Failed { message } => {
            return Err(StreamFailure::Other(format!("OpenAI's transcription failed: {message}")));
        }
        // The account behind the key has no credit left.
        RealtimeEvent::Error { code, .. } if code == "insufficient_quota" => {
            return Err(StreamFailure::CredentialRefused);
        }
        RealtimeEvent::Error { code, message } => {
            return Err(StreamFailure::Other(format!("OpenAI's error {code}: {message}")));
        }
        RealtimeEvent::Other => {}
    }
    Ok(())
}
