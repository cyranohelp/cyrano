use serde::Deserialize;
use ureq::Agent;

use crate::CloudError;
use crate::authorization_code::AuthorizationCode;

/// The token endpoint's answer (OAuth 2.0, RFC 6749 section 5.1). It is an
/// untrusted boundary: it is parsed here, once.
#[derive(Debug, Deserialize)]
pub(crate) struct TokenAnswer {
    pub(crate) access_token: String,
    /// Given for a code; not always for a refresh.
    pub(crate) id_token: Option<String>,
    /// Given for a code; for a refresh, only when the sign-in service rotates it.
    pub(crate) refresh_token: Option<String>,
    /// The access token's lifetime, in seconds.
    pub(crate) expires_in: u64,
}

#[derive(Deserialize)]
struct TokenError {
    error: String,
}

/// Exchanges a sign-in's code for tokens.
pub(crate) fn exchange_code(
    agent: &Agent,
    auth_base_url: &str,
    client_id: &str,
    authorization_code: &AuthorizationCode,
) -> Result<TokenAnswer, CloudError> {
    let form = [
        ("grant_type", "authorization_code"),
        ("client_id", client_id),
        ("code", &authorization_code.code),
        ("redirect_uri", &authorization_code.redirect_uri),
        ("code_verifier", &authorization_code.code_verifier),
    ];
    request_tokens(agent, auth_base_url, &form).map_err(|token_error| match token_error {
        Ok(error) => CloudError::Other(format!("the code of the sign-in was refused: {error}")),
        Err(cloud_error) => cloud_error,
    })
}

/// A new access token for a refresh token. A refresh token that the user
/// pool no longer accepts means the account is signed out.
pub(crate) fn refresh(
    agent: &Agent,
    auth_base_url: &str,
    client_id: &str,
    refresh_token: &str,
) -> Result<TokenAnswer, CloudError> {
    let form = [("grant_type", "refresh_token"), ("client_id", client_id), ("refresh_token", refresh_token)];
    request_tokens(agent, auth_base_url, &form).map_err(|token_error| match token_error {
        Ok(error) if error == "invalid_grant" => CloudError::SignedOut,
        Ok(error) => CloudError::Other(format!("the refresh token was refused: {error}")),
        Err(cloud_error) => cloud_error,
    })
}

/// The tokens, or the endpoint's OAuth error code, or another failure.
fn request_tokens(
    agent: &Agent,
    auth_base_url: &str,
    form: &[(&str, &str)],
) -> Result<TokenAnswer, Result<String, CloudError>> {
    let mut response = agent
        .post(format!("{auth_base_url}/oauth2/token"))
        .send_form(form.iter().copied())
        .map_err(|error| Err(CloudError::Other(format!("the sign-in service cannot be reached: {error}"))))?;
    let status = response.status();
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|error| Err(CloudError::Other(format!("the sign-in service's answer: {error}"))))?;
    if status.is_success() {
        return serde_json::from_str(&body)
            .map_err(|error| Err(CloudError::Other(format!("the sign-in service's answer: {error}"))));
    }
    match serde_json::from_str::<TokenError>(&body) {
        Ok(token_error) => Err(Ok(token_error.error)),
        Err(_) => Err(Err(CloudError::Other(format!("the sign-in service answered HTTP {status}")))),
    }
}
