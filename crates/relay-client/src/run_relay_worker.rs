use std::collections::HashMap;
use std::io::ErrorKind;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::Instant;

use cyrano_support_protocol::{ClientMessage, RequestId, ServerMessage};
use cyrano_websocket::WebSocketConnection;
use tungstenite::{Bytes, Error, Message, WebSocket};

use crate::PassedMessage;
use crate::keep_alive::KeepAlive;
use crate::sleep_detector::SleepDetector;
use crate::worker_command::WorkerCommand;

/// Owns the socket: sends the client's requests, routes each answer to its
/// request and passes the rest on `passed_messages`, until the client
/// closes or the connection ends. Dropping the channels then tells the
/// client. It pings the server as `keep_alive` says, and at once after the
/// computer slept, and ends the connection when no pong comes.
pub(crate) fn run_relay_worker(
    mut socket: WebSocket<WebSocketConnection>,
    commands: Receiver<WorkerCommand>,
    passed_messages: Sender<PassedMessage>,
    keep_alive: KeepAlive,
) {
    let mut waiting_answers: HashMap<RequestId, Sender<ServerMessage>> = HashMap::new();
    let mut last_sent_at = Instant::now();
    let mut sleep_detector = SleepDetector::new();
    // When the ping that waits for its pong was sent, if one does.
    let mut ping_sent_at: Option<Instant> = None;
    loop {
        loop {
            match commands.try_recv() {
                Ok(WorkerCommand::Request { client_message, answer }) => {
                    let request_id = client_message.request_id();
                    let text = serde_json::to_string(&client_message).expect("a client message as JSON");
                    // Within the protocol's limits, a payload that JSON
                    // escapes can still grow past one frame.
                    if text.len() > ClientMessage::MAXIMUM_FRAME_LENGTH {
                        let _ = answer.send(ServerMessage::TooLarge { request_id });
                        continue;
                    }
                    waiting_answers.insert(request_id, answer);
                    if socket.send(Message::text(text)).is_err() {
                        return;
                    }
                    last_sent_at = Instant::now();
                }
                Ok(WorkerCommand::Close) | Err(TryRecvError::Disconnected) => {
                    // The connection ends either way.
                    let _ = socket.close(None);
                    let _ = socket.flush();
                    return;
                }
                Err(TryRecvError::Empty) => break,
            }
        }
        // A socket can go half-open while the computer sleeps, sending
        // without error and never receiving: only a pong shows it alive.
        let slept = sleep_detector.slept();
        if ping_sent_at.is_none() && (slept || last_sent_at.elapsed() > keep_alive.ping_interval) {
            if socket.send(Message::Ping(Bytes::new())).is_err() {
                return;
            }
            last_sent_at = Instant::now();
            ping_sent_at = Some(last_sent_at);
        }
        if ping_sent_at.is_some_and(|ping_sent_at| ping_sent_at.elapsed() > keep_alive.pong_timeout) {
            eprintln!("cyrano: the relay server did not answer a ping: the connection is dead");
            return;
        }
        match socket.read() {
            Ok(Message::Text(text)) => match serde_json::from_str::<ServerMessage>(text.as_str()) {
                Ok(server_message) => route(server_message, &mut waiting_answers, &passed_messages),
                Err(error) => eprintln!("cyrano: the relay server sent what is not a message: {error}"),
            },
            Ok(Message::Pong(_)) => ping_sent_at = None,
            Ok(Message::Binary(_) | Message::Ping(_) | Message::Close(_) | Message::Frame(_)) => {}
            Err(Error::Io(error)) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => return,
        }
    }
}

fn route(
    server_message: ServerMessage,
    waiting_answers: &mut HashMap<RequestId, Sender<ServerMessage>>,
    passed_messages: &Sender<PassedMessage>,
) {
    let request_id = match &server_message {
        ServerMessage::Message { message } => {
            let _ = passed_messages.send(PassedMessage::RoomMessage(message.clone()));
            return;
        }
        ServerMessage::NameplatePayload { nameplate, payload } => {
            let passed_message = PassedMessage::NameplatePayload { nameplate: *nameplate, payload: payload.clone() };
            let _ = passed_messages.send(passed_message);
            return;
        }
        ServerMessage::NameplateClosed { request_id: None, nameplate } => {
            let _ = passed_messages.send(PassedMessage::NameplateClosed { nameplate: *nameplate });
            return;
        }
        ServerMessage::Error { request_id: None, message, .. } => {
            eprintln!("cyrano: the relay server could not read a request: {message}");
            return;
        }
        ServerMessage::RoomJoined { request_id }
        | ServerMessage::RoomFull { request_id }
        | ServerMessage::Sent { request_id }
        | ServerMessage::NameplateOpened { request_id, .. }
        | ServerMessage::NoNameplate { request_id }
        | ServerMessage::NameplateJoined { request_id }
        | ServerMessage::UnknownNameplate { request_id }
        | ServerMessage::NameplateSent { request_id }
        | ServerMessage::NameplateClosed { request_id: Some(request_id), .. }
        | ServerMessage::RateLimited { request_id }
        | ServerMessage::TooLarge { request_id }
        | ServerMessage::Error { request_id: Some(request_id), .. } => *request_id,
    };
    // A request whose client stopped waiting has nobody to answer.
    if let Some(answer) = waiting_answers.remove(&request_id) {
        let _ = answer.send(server_message);
    }
}
