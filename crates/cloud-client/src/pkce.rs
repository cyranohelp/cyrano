use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

use crate::CloudError;

/// The secrets of one sign-in: the PKCE code verifier (RFC 7636), which only
/// the desktop app knows until it exchanges the code, and the state, which ties
/// the browser's answer to this sign-in.
pub(crate) struct Pkce {
    pub(crate) code_verifier: String,
    pub(crate) state: String,
}

impl Pkce {
    pub(crate) fn generate() -> Result<Pkce, CloudError> {
        Ok(Pkce { code_verifier: random_text(32)?, state: random_text(16)? })
    }

    /// The S256 challenge sent with the authorization request.
    pub(crate) fn code_challenge(&self) -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(self.code_verifier.as_bytes()))
    }
}

/// `byte_count` random bytes, in URL-safe base64.
fn random_text(byte_count: usize) -> Result<String, CloudError> {
    let mut bytes = vec![0; byte_count];
    getrandom::fill(&mut bytes).map_err(|error| CloudError::Other(format!("no randomness: {error}")))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_challenge_is_the_verifiers_sha256_in_unpadded_url_safe_base64() {
        // Setup SUT
        let pkce =
            Pkce { code_verifier: "dBjftJeZ4CVP-mJ92K1vI8XIsGvFqCymFnuCgpatI5c".to_string(), state: String::new() };

        // Exercise
        let code_challenge = pkce.code_challenge();

        // Verify
        assert_eq!(code_challenge, "061EAJDbgxpW_JLmJqJpE8-8qoF03p19YO_5mBUSihA");
    }

    #[test]
    fn a_generated_verifier_has_the_length_that_rfc_7636_requires() {
        // Exercise
        let pkce = Pkce::generate().unwrap();

        // Verify
        assert!((43..=128).contains(&pkce.code_verifier.len()));
    }
}
