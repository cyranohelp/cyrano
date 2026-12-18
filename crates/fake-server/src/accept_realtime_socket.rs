use std::io::Write;
use std::net::TcpStream;

use tungstenite::WebSocket;
use tungstenite::handshake::derive_accept_key;
use tungstenite::protocol::Role;

use crate::http_request::HttpRequest;

/// Accepts the WebSocket upgrade `http_request` on `tcp_stream`, as OpenAI's
/// Realtime API does, if it carries the client secret that the fake issued.
pub(crate) fn accept_realtime_socket(
    mut tcp_stream: TcpStream,
    http_request: &HttpRequest,
    client_secret: &str,
) -> Result<WebSocket<TcpStream>, String> {
    if http_request.authorization.as_deref() != Some(format!("Bearer {client_secret}").as_str()) {
        let refusal = "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let _ = tcp_stream.write_all(refusal.as_bytes());
        return Err("the session's request has no client secret that the fake issued".to_string());
    }
    let websocket_key = http_request.websocket_key.as_deref().ok_or("the request is no WebSocket upgrade")?;
    let handshake_response = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Accept: {}\r\n\r\n",
        derive_accept_key(websocket_key.as_bytes())
    );
    tcp_stream.write_all(handshake_response.as_bytes()).map_err(|error| error.to_string())?;
    Ok(WebSocket::from_raw_socket(tcp_stream, Role::Server, None))
}
