//! The support protocol of `docs/support-protocol.md`, but its transport and
//! WebRTC, with no I/O: for the user's desktop app, for the relay
//! server, and, compiled to WebAssembly by `cyrano-support-wasm`, for the
//! helper's support app.

mod base64url;
mod hkdf_sha256;
mod keys;
mod pairing;
mod random_bytes;
mod relay_server;
mod room;
mod user_name;
mod user_photo;

pub use keys::{InvalidSupportKeyText, JoinToken, RoomId, RoomKeys, SupportKey};
pub use pairing::{
    DesktopAppPairing, DesktopAppPairingStep, PairingCode, PairingError, SupportAppPairing, SupportAppPairingStep,
};
pub use relay_server::{ClientMessage, ErrorCode, Nameplate, RequestId, ServerMessage};
pub use room::{HelperCallId, RemoteSupportSessionId, Role, RoomContent, RoomMessage, RoomMessageOpenError};
pub use user_name::UserName;
pub use user_photo::UserPhoto;
