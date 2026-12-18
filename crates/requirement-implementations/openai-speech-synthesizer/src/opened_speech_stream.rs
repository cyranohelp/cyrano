use cyrano_cloud_client::SpeechStream;
use cyrano_websocket::WebSocketUrl;

/// A session that reads a text aloud, which the desktop app may open.
pub(crate) struct OpenedSpeechStream {
    /// The Realtime API's WebSocket.
    pub(crate) url: WebSocketUrl,
    /// The provider key, or the client secret that Cyrano's server issued.
    pub(crate) bearer: String,
    /// The stream that Cyrano's server issued.
    pub(crate) speech_stream: Option<SpeechStream>,
}
