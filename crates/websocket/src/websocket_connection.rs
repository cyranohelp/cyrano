use std::io::{Read, Result, Write};
use std::net::TcpStream;

use rustls::{ClientConnection, StreamOwned};

/// The connection under a WebSocket: over TLS, as the live speech APIs and a
/// deployed relay server require, or plain, to a local server: the fake
/// server, which stands in for OpenAI, or the relay server of development,
/// neither of which can present a certificate that the desktop app trusts.
pub enum WebSocketConnection {
    /// Boxed: the TLS state is far larger than a plain socket.
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
    Plain(TcpStream),
}

impl WebSocketConnection {
    pub(crate) fn tcp_stream(&self) -> &TcpStream {
        match self {
            WebSocketConnection::Tls(tls_stream) => tls_stream.get_ref(),
            WebSocketConnection::Plain(tcp_stream) => tcp_stream,
        }
    }
}

impl Read for WebSocketConnection {
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        match self {
            WebSocketConnection::Tls(tls_stream) => tls_stream.read(buffer),
            WebSocketConnection::Plain(tcp_stream) => tcp_stream.read(buffer),
        }
    }
}

impl Write for WebSocketConnection {
    fn write(&mut self, buffer: &[u8]) -> Result<usize> {
        match self {
            WebSocketConnection::Tls(tls_stream) => tls_stream.write(buffer),
            WebSocketConnection::Plain(tcp_stream) => tcp_stream.write(buffer),
        }
    }

    fn flush(&mut self) -> Result<()> {
        match self {
            WebSocketConnection::Tls(tls_stream) => tls_stream.flush(),
            WebSocketConnection::Plain(tcp_stream) => tcp_stream.flush(),
        }
    }
}
