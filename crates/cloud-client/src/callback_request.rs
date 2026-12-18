use crate::percent_encoding::percent_decode;

/// The path the sign-in pages send the browser back to.
pub(crate) const CALLBACK_PATH: &str = "/callback";

/// What the browser asked of the loopback listener during a sign-in. Its
/// request is an untrusted boundary: it is parsed here, once. Any web page
/// open in the browser can request the listener's fixed ports, so the
/// `state` of a code or of an error, which OAuth 2.0 returns with both
/// (RFC 6749, 4.1.2 and 4.1.2.1), says which sign-in it belongs to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum CallbackRequest {
    /// The sign-in pages sent back an authorization code.
    Code { code: String, state: String },
    /// The sign-in pages sent back an error, such as `access_denied`.
    Refused { error: String, state: String },
    /// Anything else, such as the browser's request for a favicon, or a
    /// code or an error without a state, which belongs to no sign-in.
    Unrelated,
}

impl CallbackRequest {
    /// Parses the head of an HTTP request, from its request line such as
    /// `GET /callback?code=…&state=… HTTP/1.1`.
    pub(crate) fn parse(request_head: &str) -> CallbackRequest {
        let request_line = request_head.lines().next().unwrap_or_default();
        let mut request_line_parts = request_line.split(' ');
        let (Some("GET"), Some(target)) = (request_line_parts.next(), request_line_parts.next()) else {
            return CallbackRequest::Unrelated;
        };
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        if path != CALLBACK_PATH {
            return CallbackRequest::Unrelated;
        }
        let parameter = |name: &str| {
            query.split('&').find_map(|pair| {
                let (key, value) = pair.split_once('=')?;
                (key == name).then(|| percent_decode(value))
            })
        };
        match (parameter("code"), parameter("state"), parameter("error")) {
            (_, Some(state), Some(error)) => CallbackRequest::Refused { error, state },
            (Some(code), Some(state), None) => CallbackRequest::Code { code, state },
            (_, None, _) | (None, Some(_), None) => CallbackRequest::Unrelated,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_callback_with_a_code_gives_the_code_and_the_state() {
        // Exercise
        let callback_request =
            CallbackRequest::parse("GET /callback?code=abc-123&state=xyz%3D HTTP/1.1\r\nHost: localhost\r\n\r\n");

        // Verify
        assert_eq!(callback_request, CallbackRequest::Code { code: "abc-123".to_string(), state: "xyz=".to_string() });
    }

    #[test]
    fn a_callback_with_an_error_is_refused() {
        // Exercise
        let callback_request = CallbackRequest::parse("GET /callback?error=access_denied&state=xyz HTTP/1.1\r\n\r\n");

        // Verify
        assert_eq!(
            callback_request,
            CallbackRequest::Refused { error: "access_denied".to_string(), state: "xyz".to_string() }
        );
    }

    #[test]
    fn a_callback_with_an_error_but_no_state_is_unrelated() {
        // Exercise
        let callback_request = CallbackRequest::parse("GET /callback?error=access_denied HTTP/1.1\r\n\r\n");

        // Verify
        assert_eq!(callback_request, CallbackRequest::Unrelated);
    }

    #[test]
    fn a_request_for_a_favicon_is_unrelated() {
        // Exercise
        let callback_request = CallbackRequest::parse("GET /favicon.ico HTTP/1.1\r\n\r\n");

        // Verify
        assert_eq!(callback_request, CallbackRequest::Unrelated);
    }
}
