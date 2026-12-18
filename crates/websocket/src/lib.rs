//! The WebSockets that the desktop app opens as their client: those of the
//! live speech APIs, which the speech recognizers and speech synthesizers of
//! OpenAI and Gemini open with a credential, and that of the relay server,
//! which the relay client opens. Each opens over TLS, or plain only to this
//! computer, as its [`WebSocketUrl`] allows.

mod connect_failure;
mod connect_websocket;
mod websocket_connection;
mod websocket_url;

pub use connect_failure::ConnectFailure;
pub use connect_websocket::connect_websocket;
pub use websocket_connection::WebSocketConnection;
pub use websocket_url::WebSocketUrl;
