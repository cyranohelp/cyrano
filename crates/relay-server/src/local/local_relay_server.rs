use std::io;
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread;

use crate::local::channel_delivery::ChannelDelivery;
use crate::local::serve_connection::serve_connection;
use crate::storage::in_memory_relay_storage::InMemoryRelayStorage;
use crate::{ConnectionId, RelayServer};

/// The relay server on a plain `ws://` socket, with its state in memory,
/// for development and tests: `mise run relay-server:dev` runs it, and tests
/// start one in their process. A thread accepts the connections, and one
/// more serves each, until the process ends.
pub struct LocalRelayServer {
    url: String,
    server: Arc<RelayServer<InMemoryRelayStorage, ChannelDelivery>>,
}

impl LocalRelayServer {
    /// Listens on `socket_address`, whose port 0 takes a free one.
    pub fn start(socket_address: SocketAddr) -> io::Result<Self> {
        let listener = TcpListener::bind(socket_address)?;
        let socket_address = listener.local_addr()?;
        let url = format!("ws://{socket_address}");
        let server = Arc::new(RelayServer::new(InMemoryRelayStorage::default(), ChannelDelivery::default()));
        let accepting_server = Arc::clone(&server);
        thread::Builder::new().name("relay-server".to_owned()).spawn(move || {
            for (connection_number, tcp_stream) in listener.incoming().enumerate() {
                let Ok(tcp_stream) = tcp_stream else {
                    continue;
                };
                let server = Arc::clone(&accepting_server);
                let connection_id = ConnectionId(format!("connection-{connection_number}"));
                let spawned = thread::Builder::new()
                    .name(format!("relay-{connection_id}"))
                    .spawn(move || serve_connection(tcp_stream, &server, connection_id));
                if let Err(error) = spawned {
                    eprintln!("cyrano-relay-server: cannot serve a connection: {error}");
                }
            }
        })?;
        Ok(Self { url, server })
    }

    /// The server's WebSocket URL: `ws://` and the address it listens on.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Drops every connection, as a network that fails does, for the tests
    /// of reconnecting.
    pub fn drop_connections(&self) {
        self.server.delivery.drop_connections();
    }
}
