use std::sync::mpsc::Sender;

use cyrano_support_protocol::{ClientMessage, ServerMessage};

/// What the client asks of the thread that owns its socket.
pub(crate) enum WorkerCommand {
    /// Send the request, and its answer on `answer`.
    Request { client_message: ClientMessage, answer: Sender<ServerMessage> },
    /// Close the connection, and end.
    Close,
}
