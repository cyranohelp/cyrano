use cyrano_cloud_client::TranscriptionStream;
use cyrano_websocket::WebSocketUrl;
use serde_json::Value;

/// A transcription session that the desktop app may open.
pub(crate) struct OpenedStream {
    /// The Realtime API's WebSocket.
    pub(crate) url: WebSocketUrl,
    /// The provider key, or the client secret that Cyrano's server issued.
    pub(crate) bearer: String,
    /// The session's configuration, which the desktop app sends when it holds a
    /// provider key; a client secret's session is already configured.
    pub(crate) session_update: Option<Value>,
    /// The stream that Cyrano's server issued.
    pub(crate) transcription_stream: Option<TranscriptionStream>,
}
