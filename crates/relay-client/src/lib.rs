//! The desktop app's client of a relay server, as `docs/support-protocol.md`
//! specifies it: [`RelayClient`] connects over a WebSocket, joins a room,
//! sends requests and waits for their answers, and receives the messages
//! that the server passes.

mod keep_alive;
mod passed_message;
mod relay_client;
mod relay_failure;
mod relay_requests;
mod run_relay_worker;
mod sleep_detector;
mod worker_command;

pub use passed_message::PassedMessage;
pub use relay_client::RelayClient;
pub use relay_failure::RelayFailure;
