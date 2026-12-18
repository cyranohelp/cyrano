use serde::{Deserialize, Serialize};

/// Why the server refused or failed a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The access token is missing, invalid or expired: sign in again.
    Unauthorized,
    /// The account's family has no plan: redeem an invitation first.
    NoPlan,
    /// The family has used its allowance for this month.
    AllowanceExhausted,
    /// The body is malformed or a value is out of range.
    InvalidRequest,
    /// The route, or the invitation code, does not exist.
    NotFound,
    /// The guidance model no longer keeps the response that a guidance query
    /// continues, as after the conversation ended. The AI support session must start
    /// again.
    ConversationExpired,
    /// A service behind the server failed: the same request may be retried.
    ProviderFailed,
    /// The desktop app's `User-Agent` names a version older than the oldest the
    /// server serves: the user must update Cyrano. The server answers it
    /// before any route.
    DesktopAppOutdated,
}

impl ErrorCode {
    /// The HTTP status the server answers with.
    pub fn http_status(self) -> u16 {
        match self {
            ErrorCode::Unauthorized => 401,
            ErrorCode::NoPlan | ErrorCode::AllowanceExhausted => 402,
            ErrorCode::InvalidRequest => 400,
            ErrorCode::NotFound => 404,
            // Gone: the response was kept, and is no longer.
            ErrorCode::ConversationExpired => 410,
            ErrorCode::ProviderFailed => 502,
            // Upgrade Required: the desktop app reads the code, not the status.
            ErrorCode::DesktopAppOutdated => 426,
        }
    }
}
