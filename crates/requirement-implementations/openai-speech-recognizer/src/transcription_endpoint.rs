use std::sync::Arc;
use std::thread;

use cyrano_ai_support_session::RequirementError;
use cyrano_cloud_client::{
    CloudClient, Language, TranscriptionStream, TranscriptionStreamRequest, TranscriptionStreamUsage,
};
use cyrano_websocket::WebSocketUrl;
use serde_json::{Value, json};

use crate::cloud_requirement_error::cloud_requirement_error;
use crate::opened_stream::OpenedStream;
use crate::stream_failure::StreamFailure;

/// OpenAI's Realtime API's WebSocket, for transcription.
const OPENAI_TRANSCRIPTION_URL: &str = "wss://api.openai.com/v1/realtime?intent=transcription";

/// Who opens each transcription session of OpenAI's Realtime API.
pub enum TranscriptionEndpoint {
    /// The desktop app, with the user's provider key, and the model that
    /// transcribes.
    OpenAi { provider_key: String, transcription_model: String },
    /// Cyrano's server, which issues a client secret for each session,
    /// preferring `language`, the desktop app's own.
    Cyrano { cloud_client: Arc<CloudClient>, language: Language },
}

impl TranscriptionEndpoint {
    pub(crate) fn open_stream(&self) -> Result<OpenedStream, RequirementError> {
        match self {
            TranscriptionEndpoint::OpenAi { provider_key, transcription_model } => Ok(OpenedStream {
                url: websocket_url(OPENAI_TRANSCRIPTION_URL)?,
                bearer: provider_key.clone(),
                session_update: Some(session_update(transcription_model)),
                transcription_stream: None,
            }),
            TranscriptionEndpoint::Cyrano { cloud_client, language } => {
                let transcription_stream = cloud_client
                    .transcription_stream(&TranscriptionStreamRequest { language: *language })
                    .map_err(cloud_requirement_error)?;
                Ok(OpenedStream {
                    url: websocket_url(&transcription_stream.url)?,
                    bearer: transcription_stream.client_secret.clone(),
                    session_update: None,
                    transcription_stream: Some(transcription_stream),
                })
            }
        }
    }

    /// Reports the seconds streamed to Cyrano's server, on a thread of its
    /// own so that the final transcript does not wait for it. A failure only
    /// goes to the standard error: the stream is over either way.
    pub(crate) fn report_usage(&self, opened_stream: &OpenedStream, streamed_bytes: usize) {
        let (TranscriptionEndpoint::Cyrano { cloud_client, .. }, Some(transcription_stream)) =
            (self, &opened_stream.transcription_stream)
        else {
            return;
        };
        let bytes_per_second = (TranscriptionStream::SAMPLE_RATE * 2) as usize;
        let transcription_stream_usage = TranscriptionStreamUsage {
            stream_id: transcription_stream.id,
            seconds: streamed_bytes.div_ceil(bytes_per_second) as u32,
        };
        let cloud_client = Arc::clone(cloud_client);
        thread::spawn(move || {
            if let Err(error) = cloud_client.report_transcription_stream_usage(&transcription_stream_usage) {
                eprintln!("cyrano: the usage of a transcription stream was not reported: {error}");
            }
        });
    }

    /// The AI support session's error for a failed stream: a refused provider key is
    /// the user's to fix; a refused client secret is not.
    pub(crate) fn requirement_error(&self, stream_failure: StreamFailure) -> RequirementError {
        match (self, stream_failure) {
            (TranscriptionEndpoint::OpenAi { .. }, StreamFailure::CredentialRefused) => {
                RequirementError::ProviderKeyRefused
            }
            (TranscriptionEndpoint::Cyrano { .. }, StreamFailure::CredentialRefused) => {
                RequirementError::new("the speech recognizer: OpenAI refused the client secret")
            }
            (
                TranscriptionEndpoint::OpenAi { .. } | TranscriptionEndpoint::Cyrano { .. },
                StreamFailure::Other(message),
            ) => RequirementError::new(format!("the speech recognizer: {message}")),
        }
    }
}

/// The WebSocket URL of a transcription session, the Realtime API's or the
/// one that Cyrano's server issued.
fn websocket_url(url: &str) -> Result<WebSocketUrl, RequirementError> {
    WebSocketUrl::try_from(url).map_err(|error| RequirementError::new(format!("the speech recognizer: {error}")))
}

/// The transcription session's configuration, when the desktop app opens it
/// with a provider key.
fn session_update(transcription_model: &str) -> Value {
    // The languages the user may speak: every one the desktop app speaks. They
    // are hints, not limits.
    let languages: Vec<&str> = cyrano_ai_support_session::Language::ALL.into_iter().map(language_code).collect();
    json!({
        "type": "session.update",
        "session": {
            "type": "transcription",
            "audio": {
                "input": {
                    "format": { "type": "audio/pcm", "rate": TranscriptionStream::SAMPLE_RATE },
                    "transcription": { "model": transcription_model, "languages": languages },
                    // The desktop app commits the audio when the user has
                    // finished speaking.
                    "turn_detection": null
                }
            }
        }
    })
}

/// The ISO 639-1 code by which OpenAI knows `language`.
fn language_code(language: cyrano_ai_support_session::Language) -> &'static str {
    match language {
        cyrano_ai_support_session::Language::Italian => "it",
        cyrano_ai_support_session::Language::English => "en",
        cyrano_ai_support_session::Language::Lithuanian => "lt",
        cyrano_ai_support_session::Language::Spanish => "es",
        cyrano_ai_support_session::Language::French => "fr",
        cyrano_ai_support_session::Language::German => "de",
        cyrano_ai_support_session::Language::Portuguese => "pt",
        cyrano_ai_support_session::Language::Polish => "pl",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_session_offers_every_language_of_the_desktop_app() {
        // Exercise
        let session_update = session_update("gpt-live-transcribe");

        // Verify
        assert_eq!(
            session_update["session"]["audio"]["input"]["transcription"]["languages"],
            json!(["it", "en", "lt", "es", "fr", "de", "pt", "pl"])
        );
    }
}
