//! The percent-encoding of URL query values (RFC 3986).

/// Encodes every byte but the unreserved characters.
pub(crate) fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => char::from(byte).to_string(),
            other_byte => format!("%{other_byte:02X}"),
        })
        .collect()
}

/// Decodes `%XX` escapes, and `+` as a space as in a form. An invalid escape
/// stays as it is.
pub(crate) fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded_bytes = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let escaped_byte = (bytes[index] == b'%')
            .then(|| text.get(index + 1..index + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match (bytes[index], escaped_byte) {
            (_, Some(escaped_byte)) => {
                decoded_bytes.push(escaped_byte);
                index += 3;
            }
            (b'+', None) => {
                decoded_bytes.push(b' ');
                index += 1;
            }
            (byte, None) => {
                decoded_bytes.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded_bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_redirect_uri_is_encoded_for_a_query() {
        // Exercise and verify
        assert_eq!(percent_encode("http://localhost:47831/callback"), "http%3A%2F%2Flocalhost%3A47831%2Fcallback");
    }

    #[test]
    fn escapes_and_pluses_are_decoded() {
        // Exercise and verify
        assert_eq!(percent_decode("access+denied%3A%20no"), "access denied: no");
    }

    #[test]
    fn an_invalid_escape_stays_as_it_is() {
        // Exercise and verify
        assert_eq!(percent_decode("100%zz"), "100%zz");
    }
}
