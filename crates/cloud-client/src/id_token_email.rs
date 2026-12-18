use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;

use crate::CloudError;

#[derive(Deserialize)]
struct IdTokenClaims {
    email: String,
}

/// The email in an ID token's claims. The token came straight from the
/// token endpoint over HTTPS, and the email only names the account to the
/// user, so its signature is not checked.
pub(crate) fn id_token_email(id_token: &str) -> Result<String, CloudError> {
    let invalid = || CloudError::Other("the sign-in's ID token has no email".to_string());
    let payload = id_token.split('.').nth(1).ok_or_else(invalid)?;
    let payload_json = URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')).map_err(|_| invalid())?;
    let claims: IdTokenClaims = serde_json::from_slice(&payload_json).map_err(|_| invalid())?;
    Ok(claims.email)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_email_is_read_from_the_tokens_payload() {
        // Setup SUT
        let payload = URL_SAFE_NO_PAD.encode(r#"{"sub":"1234","email":"maria@example.com"}"#);
        let id_token = format!("eyJhbGciOiJSUzI1NiJ9.{payload}.c2lnbmF0dXJl");

        // Exercise
        let email = id_token_email(&id_token);

        // Verify
        assert_eq!(email, Ok("maria@example.com".to_string()));
    }

    #[test]
    fn a_token_without_a_payload_is_an_error() {
        // Exercise and verify
        assert!(id_token_email("not-a-token").is_err());
    }
}
