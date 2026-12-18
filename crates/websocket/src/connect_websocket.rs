use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::{Duration, Instant};

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::HandshakeError;
use tungstenite::http::HeaderValue;
use tungstenite::{Error, WebSocket};

use crate::{ConnectFailure, WebSocketConnection, WebSocketUrl};

/// The longest that opening the connection and its handshakes may take.
const CONNECTING_TIMEOUT: Duration = Duration::from_secs(10);

/// Opens the WebSocket at `websocket_url`, with the header of `credential_header`, its
/// name and its value, when there is one. A URL comes from the desktop app
/// itself, its configuration, or the server that it already trusts with its
/// account, so the desktop app connects to the host that the URL names; a
/// [`WebSocketUrl`] is never plain but to this computer. Its reads then wait
/// at most `read_timeout`, so that one thread can both send and read.
pub fn connect_websocket(
    websocket_url: &WebSocketUrl,
    credential_header: Option<(&'static str, &str)>,
    read_timeout: Duration,
) -> Result<WebSocket<WebSocketConnection>, ConnectFailure> {
    let failure = |message: String| ConnectFailure::Other(message);
    let host = websocket_url.host();
    let socket_addresses: Vec<SocketAddr> = (host, websocket_url.port())
        .to_socket_addrs()
        .map_err(|error| failure(format!("cannot find {host}: {error}")))?
        .collect();
    let tcp_stream = connect_tcp(host, &socket_addresses).map_err(failure)?;
    let describe = |error: std::io::Error| failure(format!("the connection to {host}: {error}"));
    tcp_stream.set_nodelay(true).map_err(describe)?;
    tcp_stream.set_read_timeout(Some(CONNECTING_TIMEOUT)).map_err(describe)?;
    let websocket_connection = if websocket_url.uses_tls() {
        WebSocketConnection::Tls(Box::new(tls_stream(host, tcp_stream).map_err(failure)?))
    } else {
        WebSocketConnection::Plain(tcp_stream)
    };
    let mut request =
        websocket_url.as_str().into_client_request().map_err(|error| failure(format!("the URL: {error}")))?;
    if let Some((credential_header_name, credential_header_value)) = credential_header {
        let credential = HeaderValue::from_str(credential_header_value)
            .map_err(|_| failure("the credential is not a header's value".to_string()))?;
        request.headers_mut().insert(credential_header_name, credential);
    }
    let mut handshake = tungstenite::client(request, websocket_connection);
    let deadline = Instant::now() + CONNECTING_TIMEOUT;
    let websocket = loop {
        match handshake {
            Ok((websocket, _response)) => break websocket,
            Err(HandshakeError::Interrupted(mid_handshake)) if Instant::now() < deadline => {
                handshake = mid_handshake.handshake();
            }
            Err(HandshakeError::Interrupted(_)) => {
                return Err(failure("the WebSocket handshake took too long".to_string()));
            }
            Err(HandshakeError::Failure(Error::Http(response))) if matches!(response.status().as_u16(), 401 | 403) => {
                return Err(ConnectFailure::CredentialRefused);
            }
            Err(HandshakeError::Failure(Error::Http(response))) => {
                let body = response.body().as_deref().map(String::from_utf8_lossy).unwrap_or_default();
                return Err(failure(format!("{host} refused the WebSocket with HTTP {}: {body}", response.status())));
            }
            Err(HandshakeError::Failure(error)) => {
                return Err(failure(format!("the WebSocket handshake failed: {error}")));
            }
        }
    };
    websocket.get_ref().tcp_stream().set_read_timeout(Some(read_timeout)).map_err(describe)?;
    Ok(websocket)
}

/// Connects to the first of the host's addresses that answers: `localhost`
/// may resolve to IPv6 first, where a local server does not listen, and a
/// host of a live speech API may have an address that does not answer.
fn connect_tcp(host: &str, socket_addresses: &[SocketAddr]) -> Result<TcpStream, String> {
    let mut last_error = format!("{host} has no address");
    for socket_address in socket_addresses {
        match TcpStream::connect_timeout(socket_address, CONNECTING_TIMEOUT) {
            Ok(tcp_stream) => return Ok(tcp_stream),
            Err(error) => last_error = format!("cannot connect to {host}: {error}"),
        }
    }
    Err(last_error)
}

fn tls_stream(host: &str, tcp_stream: TcpStream) -> Result<StreamOwned<ClientConnection, TcpStream>, String> {
    let server_name = ServerName::try_from(host.to_string()).map_err(|error| error.to_string())?;
    let client_connection =
        ClientConnection::new(Arc::new(client_config()?), server_name).map_err(|error| error.to_string())?;
    Ok(StreamOwned::new(client_connection, tcp_stream))
}

/// The provider and the roots of ureq's agents: aws-lc-rs, whose key
/// exchange is post-quantum hybrid, X25519MLKEM768, wherever the server
/// offers it, and the roots of webpki-roots.
fn client_config() -> Result<ClientConfig, String> {
    Ok(ClientConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|error| error.to_string())?
        .with_root_certificates(RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()))
        .with_no_client_auth())
}

/// Against a WebSocket server in the test's process, on a free port.
#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;

    use rustls::NamedGroup;
    use tungstenite::handshake::server::{ErrorResponse, Request, Response};

    use super::*;

    /// Accepts one WebSocket on a free port of localhost, answering its
    /// handshake with `answer`, and sends on the receiver the value of the
    /// header `header_name` that the handshake carried.
    fn start_websocket_server(
        header_name: &'static str,
        answer: fn(Response) -> Result<Response, ErrorResponse>,
    ) -> (SocketAddr, Receiver<Option<String>>) {
        let tcp_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let socket_address = tcp_listener.local_addr().unwrap();
        let (header_value_sender, header_values) = mpsc::channel();
        thread::spawn(move || {
            let (tcp_stream, _) = tcp_listener.accept().unwrap();
            let _ = tungstenite::accept_hdr(tcp_stream, |request: &Request, response: Response| {
                let header_value = request.headers().get(header_name).map(|value| value.to_str().unwrap().to_string());
                header_value_sender.send(header_value).unwrap();
                answer(response)
            });
        });
        (socket_address, header_values)
    }

    #[test]
    fn the_credential_header_reaches_the_server() {
        // Setup SUT
        let (socket_address, header_values) = start_websocket_server("x-goog-api-key", Ok);

        // Exercise
        connect_websocket(
            &WebSocketUrl::try_from(format!("ws://{socket_address}/live").as_str()).unwrap(),
            Some(("x-goog-api-key", "provider key")),
            Duration::from_secs(1),
        )
        .unwrap();

        // Verify
        assert_eq!(header_values.recv().unwrap().as_deref(), Some("provider key"));
    }

    #[test]
    fn a_websocket_without_a_credential_sends_no_credential_header() {
        // Setup SUT
        let (socket_address, header_values) = start_websocket_server("authorization", Ok);

        // Exercise
        let websocket_url = WebSocketUrl::try_from(format!("ws://{socket_address}/").as_str()).unwrap();
        connect_websocket(&websocket_url, None, Duration::from_secs(1)).unwrap();

        // Verify
        assert_eq!(header_values.recv().unwrap(), None);
    }

    #[test]
    fn a_handshake_answered_with_401_is_a_refused_credential() {
        // Setup SUT
        let (socket_address, _header_values) = start_websocket_server("authorization", |_| {
            Err(tungstenite::http::Response::builder().status(401).body(None).unwrap())
        });

        // Exercise
        let result = connect_websocket(
            &WebSocketUrl::try_from(format!("ws://{socket_address}/").as_str()).unwrap(),
            Some(("authorization", "Bearer revoked")),
            Duration::from_secs(1),
        );

        // Verify
        assert_eq!(result.err(), Some(ConnectFailure::CredentialRefused));
    }

    #[test]
    fn the_tls_configuration_offers_post_quantum_key_exchange_first() {
        // Exercise
        let client_config = client_config().unwrap();
        let key_exchange_groups: Vec<NamedGroup> =
            client_config.crypto_provider().kx_groups.iter().map(|kx_group| kx_group.name()).collect();

        // Verify
        assert_eq!(key_exchange_groups.first(), Some(&NamedGroup::X25519MLKEM768), "{key_exchange_groups:?}");
    }

    #[test]
    fn connecting_tries_the_next_address_when_one_refuses() {
        // Setup SUT
        let tcp_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let listening_address = tcp_listener.local_addr().unwrap();
        // A port that was free a moment ago, where nothing listens now.
        let refusing_address = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();

        // Exercise
        let tcp_stream = connect_tcp("localhost", &[refusing_address, listening_address]).unwrap();

        // Verify
        assert_eq!(tcp_stream.peer_addr().unwrap(), listening_address);
    }
}
