use std::io::Read;

/// One HTTP/1.1 request, as far as the fake server needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HttpRequest {
    pub(crate) method: String,
    pub(crate) path: String,
    /// The `Authorization` header's value, if it has one.
    pub(crate) authorization: Option<String>,
    /// The `Sec-WebSocket-Key` header's value, if the request upgrades to a
    /// WebSocket.
    pub(crate) websocket_key: Option<String>,
    pub(crate) body: String,
}

impl HttpRequest {
    /// Reads the request's head, then as much body as its `Content-Length`
    /// says. The desktop app's HTTP client always sends one with a body.
    pub(crate) fn read(reader: &mut impl Read) -> Result<HttpRequest, String> {
        let mut received = Vec::new();
        let mut buffer = [0; 16 * 1024];
        let head_length = loop {
            if let Some(position) = received.windows(4).position(|window| window == b"\r\n\r\n") {
                break position;
            }
            let read = reader.read(&mut buffer).map_err(|error| error.to_string())?;
            if read == 0 {
                return Err("the connection closed before the request's head ended".to_string());
            }
            received.extend_from_slice(&buffer[..read]);
        };
        let head = String::from_utf8_lossy(&received[..head_length]).into_owned();
        let mut request_line = head.split("\r\n").next().unwrap_or_default().split(' ');
        let method = request_line.next().unwrap_or_default().to_string();
        let path = request_line.next().unwrap_or_default().to_string();
        let header = |name: &str| {
            head.split("\r\n").skip(1).find_map(|line| {
                let (header_name, value) = line.split_once(':')?;
                header_name.eq_ignore_ascii_case(name).then(|| value.trim().to_string())
            })
        };
        let content_length = match header("Content-Length") {
            Some(length) => length.parse::<usize>().map_err(|error| format!("Content-Length {length:?}: {error}"))?,
            None => 0,
        };
        let mut body = received.split_off(head_length + 4);
        while body.len() < content_length {
            let read = reader.read(&mut buffer).map_err(|error| error.to_string())?;
            if read == 0 {
                return Err("the connection closed before the request's body ended".to_string());
            }
            body.extend_from_slice(&buffer[..read]);
        }
        body.truncate(content_length);
        let body = String::from_utf8(body).map_err(|error| format!("the body is not UTF-8: {error}"))?;
        Ok(HttpRequest {
            method,
            path,
            authorization: header("Authorization"),
            websocket_key: header("Sec-WebSocket-Key"),
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_reads_into_its_method_path_authorization_and_body() {
        // Exercise
        let bytes = b"POST /v1/speech-streams HTTP/1.1\r\nHost: 127.0.0.1\r\nauthorization: Bearer token\r\n\
                      Content-Length: 13\r\n\r\n{\"text\":\"a\"}\n";
        let http_request = HttpRequest::read(&mut &bytes[..]);

        // Verify
        assert_eq!(
            http_request,
            Ok(HttpRequest {
                method: "POST".to_string(),
                path: "/v1/speech-streams".to_string(),
                authorization: Some("Bearer token".to_string()),
                websocket_key: None,
                body: "{\"text\":\"a\"}\n".to_string(),
            })
        );
    }

    #[test]
    fn a_request_without_content_length_has_an_empty_body() {
        // Exercise
        let bytes = b"GET /v1/account HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
        let http_request = HttpRequest::read(&mut &bytes[..]);

        // Verify
        assert_eq!(http_request.map(|http_request| http_request.body), Ok(String::new()));
    }

    #[test]
    fn a_request_whose_body_is_cut_short_is_an_error() {
        // Exercise
        let bytes = b"POST /v1/speech-streams HTTP/1.1\r\nContent-Length: 100\r\n\r\n{}";
        let http_request = HttpRequest::read(&mut &bytes[..]);

        // Verify
        assert!(http_request.is_err());
    }
}
