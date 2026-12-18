/// What the browser sign-in gives, to exchange for tokens.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AuthorizationCode {
    pub(crate) code: String,
    /// The redirect URI of the authorization request, which the token request
    /// repeats.
    pub(crate) redirect_uri: String,
    pub(crate) code_verifier: String,
}
