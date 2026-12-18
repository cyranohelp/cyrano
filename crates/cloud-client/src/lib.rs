//! The desktop app's account, and its client of Cyrano's server:
//! sign-in through the browser, the stored refresh token, fresh access
//! tokens, and one typed call for each route of the cloud protocol. It
//! re-exports the protocol's types that its callers need.

mod api_answer;
mod authorization_code;
mod callback_request;
mod cloud_client;
mod cloud_error;
mod id_token_email;
mod percent_encoding;
mod pkce;
mod sign_in_page_text;
mod sign_in_with_browser;
mod stored_account;
#[cfg(test)]
mod test_server;
mod token_endpoint;

pub use cloud_client::CloudClient;
pub use cloud_error::CloudError;
pub use cyrano_cloud_protocol::{
    Account, DesktopAppUserAgent, EndConversationRequest, GuidanceAnswer, GuidanceRequest, Language, Plan, Platform,
    QueryReason, SpeechStream, SpeechStreamRequest, SpeechStreamUsage, StepOutcome, TranscriptionStream,
    TranscriptionStreamRequest, TranscriptionStreamUsage,
};
