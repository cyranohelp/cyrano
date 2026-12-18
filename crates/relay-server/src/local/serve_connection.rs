use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::mpsc::TryRecvError;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cyrano_support_protocol::ClientMessage;
use pollster::block_on;
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{Error, Message};

use crate::local::channel_delivery::ChannelDelivery;
use crate::storage::in_memory_relay_storage::InMemoryRelayStorage;
use crate::{ConnectionId, RelayServer};

/// How long a read waits before the thread writes what the server passed
/// to the connection.
const POLL_INTERVAL: Duration = Duration::from_millis(10);
/// The longest that the WebSocket handshake may take.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
/// API Gateway's limit of a connection's life, so that the local server ends
/// what the deployed one would: a room past its lifetime holds no connection
/// that still lasts.
const MAXIMUM_CONNECTION_DURATION: Duration = Duration::from_secs(2 * 60 * 60);
/// API Gateway's limit of messages, so that the local server refuses what the
/// deployed one would; its limit of frames is that of a client's message.
const MAXIMUM_MESSAGE_SIZE: usize = 128 * 1024;

/// Serves one client on its own thread, until either side closes.
pub(crate) fn serve_connection(
    tcp_stream: TcpStream,
    server: &RelayServer<InMemoryRelayStorage, ChannelDelivery>,
    connection_id: ConnectionId,
) {
    if tcp_stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT)).is_err() {
        return;
    }
    let configuration = WebSocketConfig::default()
        .max_frame_size(Some(ClientMessage::MAXIMUM_FRAME_LENGTH))
        .max_message_size(Some(MAXIMUM_MESSAGE_SIZE));
    let Ok(mut socket) = tungstenite::accept_with_config(tcp_stream, Some(configuration)) else {
        return;
    };
    if socket.get_ref().set_read_timeout(Some(POLL_INTERVAL)).is_err() {
        return;
    }
    let outgoing_messages = server.delivery.register(&connection_id);
    let connected_at = Instant::now();
    if block_on(server.connect(&connection_id, now())).is_ok() {
        'connection: loop {
            if connected_at.elapsed() >= MAXIMUM_CONNECTION_DURATION {
                break 'connection;
            }
            loop {
                match outgoing_messages.try_recv() {
                    Ok(text) => {
                        if socket.send(Message::text(text)).is_err() {
                            break 'connection;
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    // `LocalRelayServer::drop_connections` dropped it.
                    Err(TryRecvError::Disconnected) => break 'connection,
                }
            }
            match socket.read() {
                Ok(Message::Text(text)) => block_on(server.receive(&connection_id, text.as_str(), now())),
                // The protocol's messages are JSON text: anything else is
                // answered as a message that is not a request.
                Ok(Message::Binary(_)) => block_on(server.receive(&connection_id, "", now())),
                // tungstenite answers pings and closes by itself.
                Ok(Message::Ping(_) | Message::Pong(_) | Message::Close(_) | Message::Frame(_)) => {}
                Err(Error::Io(error)) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(_) => break 'connection,
            }
        }
    }
    if let Err(failure) = block_on(server.disconnect(&connection_id, now())) {
        eprintln!("cyrano-relay-server: the end of a connection failed: {failure}");
    }
    server.delivery.unregister(&connection_id);
}

/// The time, in milliseconds since the Unix epoch.
fn now() -> u64 {
    // A time before 1970 cannot come from the clock.
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX)
}
