use std::sync::Arc;

use cyrano_ai_support_session::Language;
use cyrano_cloud_client::{CloudClient, SpeechStreamRequest, SpeechStreamUsage};
use cyrano_websocket::WebSocketUrl;

use crate::opened_speech_stream::OpenedSpeechStream;
use crate::response_usage::ResponseUsage;
use crate::stream_failure::StreamFailure;

/// Cyrano's voice, when its server issues the stream: a male voice, as
/// Cyrano is a male character. The site's demos speak with it too:
/// `packages/site/scripts/demoVoices/speakAsCyrano.ts`.
const CYRANO_VOICE: &str = "echo";

/// OpenAI's Realtime API's WebSocket.
const OPENAI_REALTIME_URL: &str = "wss://api.openai.com/v1/realtime";

/// Who opens each session of OpenAI's Realtime API that reads a text aloud.
pub enum SpeechEndpoint {
    /// The desktop app, with the user's provider key, and the model that
    /// reads aloud with `voice`, each by OpenAI's name of it.
    OpenAi { provider_key: String, speech_model: String, voice: String },
    /// Cyrano's server, which issues a client secret for each session.
    Cyrano { cloud_client: Arc<CloudClient> },
}

impl SpeechEndpoint {
    /// A session for a text in `language`.
    pub(crate) fn open_stream(&self, language: Language) -> Result<OpenedSpeechStream, String> {
        match self {
            SpeechEndpoint::OpenAi { provider_key, speech_model, .. } => Ok(OpenedSpeechStream {
                url: WebSocketUrl::try_from(format!("{OPENAI_REALTIME_URL}?model={speech_model}").as_str())?,
                bearer: provider_key.clone(),
                speech_stream: None,
            }),
            SpeechEndpoint::Cyrano { cloud_client } => {
                let language = match language {
                    Language::Italian => cyrano_cloud_client::Language::It,
                    Language::English => cyrano_cloud_client::Language::En,
                    Language::Lithuanian => cyrano_cloud_client::Language::Lt,
                    Language::Spanish => cyrano_cloud_client::Language::Es,
                    Language::French => cyrano_cloud_client::Language::Fr,
                    Language::German => cyrano_cloud_client::Language::De,
                    Language::Portuguese => cyrano_cloud_client::Language::Pt,
                    Language::Polish => cyrano_cloud_client::Language::Pl,
                };
                let speech_stream = cloud_client
                    .speech_stream(&SpeechStreamRequest { language })
                    .map_err(|cloud_error| format!("Cyrano's server issued no speech stream: {cloud_error}"))?;
                Ok(OpenedSpeechStream {
                    url: WebSocketUrl::try_from(speech_stream.url.as_str()).map_err(|error| {
                        format!("Cyrano's server issued a speech stream that the desktop app does not open: {error}")
                    })?,
                    bearer: speech_stream.client_secret.clone(),
                    speech_stream: Some(speech_stream),
                })
            }
        }
    }

    /// The voice that reads aloud, by OpenAI's name of it.
    pub(crate) fn voice(&self) -> &str {
        match self {
            SpeechEndpoint::OpenAi { voice, .. } => voice,
            SpeechEndpoint::Cyrano { .. } => CYRANO_VOICE,
        }
    }

    /// Reports the tokens of a stream to Cyrano's server. A failure only
    /// goes to the standard error: the stream is over either way.
    pub(crate) fn report_usage(&self, opened_speech_stream: &OpenedSpeechStream, response_usage: ResponseUsage) {
        let (SpeechEndpoint::Cyrano { cloud_client }, Some(speech_stream)) =
            (self, &opened_speech_stream.speech_stream)
        else {
            return;
        };
        let speech_stream_usage = SpeechStreamUsage {
            stream_id: speech_stream.id,
            input_tokens: response_usage.input_tokens,
            output_text_tokens: response_usage.output_text_tokens,
            output_audio_tokens: response_usage.output_audio_tokens,
        };
        if let Err(error) = cloud_client.report_speech_stream_usage(&speech_stream_usage) {
            eprintln!("cyrano: the usage of a speech stream was not reported: {error}");
        }
    }

    /// The message of a failed stream: a refused provider key is the user's
    /// to fix; a refused client secret is not.
    pub(crate) fn failure_message(&self, stream_failure: StreamFailure) -> String {
        match (self, stream_failure) {
            (SpeechEndpoint::OpenAi { .. }, StreamFailure::CredentialRefused) => {
                "OpenAI refused the provider key".to_string()
            }
            (SpeechEndpoint::Cyrano { .. }, StreamFailure::CredentialRefused) => {
                "OpenAI refused the client secret".to_string()
            }
            (SpeechEndpoint::OpenAi { .. } | SpeechEndpoint::Cyrano { .. }, StreamFailure::Other(message)) => message,
        }
    }
}
