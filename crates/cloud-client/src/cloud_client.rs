use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use cyrano_cloud_protocol::{
    Account, DesktopAppUserAgent, EndConversationRequest, GuidanceAnswer, GuidanceRequest, Language,
    RedeemInvitationRequest, Route, SpeechStream, SpeechStreamRequest, SpeechStreamUsage, TranscriptionStream,
    TranscriptionStreamRequest, TranscriptionStreamUsage,
};
use serde::Serialize;
use ureq::Agent;
use ureq::http::Response;

use crate::CloudError;
use crate::api_answer::{api_answer, empty_api_answer};
use crate::id_token_email::id_token_email;
use crate::sign_in_with_browser::sign_in_with_browser;
use crate::stored_account::StoredAccount;
use crate::token_endpoint::{TokenAnswer, exchange_code, refresh};

/// The desktop app's OAuth client at the sign-in service: a public client,
/// with no secret, that signs in with an authorization code and PKCE. A new
/// sign-in service needs a new release with its client.
const CLIENT_ID: &str = "3qv84e6j4rrr55304rqt2a7g97";
/// A guidance request waits for the guidance model, which may think a while.
const TIMEOUT: Duration = Duration::from_secs(120);
/// An access token this close to its expiry is refreshed first.
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

/// The desktop app's account and its client of Cyrano's server. It keeps the
/// signed-in account's refresh token in a file, and an access token in
/// memory, refreshed when it expires. Its calls block: callers make them off
/// the threads that must not wait.
pub struct CloudClient {
    api_base_url: String,
    auth_base_url: String,
    account_path: PathBuf,
    agent: Agent,
    access_token: Mutex<Option<AccessToken>>,
    /// The number of the latest sign-in, which ends any older one still
    /// waiting for the browser.
    latest_sign_in_number: AtomicU64,
}

/// Reads a route's answer: [`api_answer`] or [`empty_api_answer`].
type ReadAnswer<Answer> = fn(Response<ureq::Body>) -> Result<Answer, CloudError>;

struct AccessToken {
    token: String,
    expires_at: Instant,
}

impl CloudClient {
    /// `api_base_url` and `auth_base_url` have no trailing slash. The account
    /// is kept at `account_path`. Every request names the desktop app with
    /// `desktop_app_user_agent`.
    pub fn new(
        api_base_url: String,
        auth_base_url: String,
        account_path: PathBuf,
        desktop_app_user_agent: &DesktopAppUserAgent,
    ) -> CloudClient {
        let agent = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(TIMEOUT))
            .user_agent(desktop_app_user_agent.header_value())
            .build()
            .into();
        CloudClient {
            api_base_url,
            auth_base_url,
            account_path,
            agent,
            access_token: Mutex::new(None),
            latest_sign_in_number: AtomicU64::new(0),
        }
    }

    /// The signed-in account's email, or `None` when no account is signed in.
    pub fn signed_in_email(&self) -> Result<Option<String>, CloudError> {
        Ok(StoredAccount::load(&self.account_path)?.map(|stored_account| stored_account.email))
    }

    /// Signs in through the sign-in pages, in the system browser, and keeps
    /// the account. It returns once the user has finished in the browser, or
    /// given up; `language` is the pages' language, where they have it. A
    /// new sign-in ends one still waiting for the browser, which fails, so
    /// that the user can start again after leaving one unfinished.
    pub fn sign_in(&self, language: Language) -> Result<String, CloudError> {
        let sign_in_number = self.latest_sign_in_number.fetch_add(1, Ordering::SeqCst) + 1;
        let replaced = || self.latest_sign_in_number.load(Ordering::SeqCst) != sign_in_number;
        let authorization_code = sign_in_with_browser(&self.auth_base_url, CLIENT_ID, language, &replaced)?;
        let token_answer = exchange_code(&self.agent, &self.auth_base_url, CLIENT_ID, &authorization_code)?;
        let missing = |token| CloudError::Other(format!("the sign-in gave no {token}"));
        let email = id_token_email(token_answer.id_token.as_deref().ok_or_else(|| missing("ID token"))?)?;
        let refresh_token = token_answer.refresh_token.clone().ok_or_else(|| missing("refresh token"))?;
        StoredAccount { email: email.clone(), refresh_token }.save(&self.account_path)?;
        self.keep_access_token(&token_answer);
        Ok(email)
    }

    /// Forgets the account on this computer.
    pub fn sign_out(&self) -> Result<(), CloudError> {
        *self.access_token.lock().unwrap_or_else(PoisonError::into_inner) = None;
        StoredAccount::delete(&self.account_path)
    }

    pub fn account(&self) -> Result<Account, CloudError> {
        self.authorized_call(Route::Account, None::<&()>, api_answer)
    }

    /// Redeems an invitation code for the account's family. An unknown or
    /// used-up code is [`CloudError::NotFound`].
    pub fn redeem_invitation(&self, code: &str) -> Result<Account, CloudError> {
        let redeem_invitation_request = RedeemInvitationRequest { code: code.trim().to_string() };
        self.authorized_call(Route::RedeemInvitation, Some(&redeem_invitation_request), api_answer)
    }

    pub fn guidance(&self, guidance_request: &GuidanceRequest) -> Result<GuidanceAnswer, CloudError> {
        self.authorized_call(Route::Guidance, Some(guidance_request), api_answer)
    }

    /// Tells the server that an AI support session's conversation has ended, so that
    /// OpenAI deletes the responses that it kept of it.
    pub fn end_conversation(&self, end_conversation_request: &EndConversationRequest) -> Result<(), CloudError> {
        self.authorized_call(Route::EndConversation, Some(end_conversation_request), empty_api_answer)
    }

    /// A transcription session of OpenAI's Realtime API, with a secret that
    /// opens it, which the server issues.
    pub fn transcription_stream(
        &self,
        transcription_stream_request: &TranscriptionStreamRequest,
    ) -> Result<TranscriptionStream, CloudError> {
        self.authorized_call(Route::TranscriptionStreams, Some(transcription_stream_request), api_answer)
    }

    /// Reports how much audio a transcription stream carried, once it has
    /// ended.
    pub fn report_transcription_stream_usage(
        &self,
        transcription_stream_usage: &TranscriptionStreamUsage,
    ) -> Result<(), CloudError> {
        self.authorized_call(Route::TranscriptionStreamUsage, Some(transcription_stream_usage), empty_api_answer)
    }

    /// A session of OpenAI's Realtime API that reads a text aloud, with a
    /// secret that opens it.
    pub fn speech_stream(&self, speech_stream_request: &SpeechStreamRequest) -> Result<SpeechStream, CloudError> {
        self.authorized_call(Route::SpeechStreams, Some(speech_stream_request), api_answer)
    }

    /// Reports the tokens that a speech stream used, once it has ended.
    pub fn report_speech_stream_usage(&self, speech_stream_usage: &SpeechStreamUsage) -> Result<(), CloudError> {
        self.authorized_call(Route::SpeechStreamUsage, Some(speech_stream_usage), empty_api_answer)
    }

    /// Calls `route` with the access token, and reads its answer with
    /// `read_answer`. When the server no longer takes the token, as after its
    /// revocation, it tries once more with a fresh one.
    fn authorized_call<Body: Serialize, Answer>(
        &self,
        route: Route,
        body: Option<&Body>,
        read_answer: ReadAnswer<Answer>,
    ) -> Result<Answer, CloudError> {
        match self.call(route, body, &self.fresh_access_token()?, read_answer) {
            Err(CloudError::SignedOut) => {
                *self.access_token.lock().unwrap_or_else(PoisonError::into_inner) = None;
                self.call(route, body, &self.fresh_access_token()?, read_answer)
            }
            answer => answer,
        }
    }

    /// A `GET` without a body, else a `POST` of the body as JSON.
    fn call<Body: Serialize, Answer>(
        &self,
        route: Route,
        body: Option<&Body>,
        access_token: &str,
        read_answer: ReadAnswer<Answer>,
    ) -> Result<Answer, CloudError> {
        let url = format!("{}{}", self.api_base_url, route.path());
        let authorization = format!("Bearer {access_token}");
        let response = match body {
            Some(body) => self.agent.post(url).header("Authorization", &authorization).send_json(body),
            None => self.agent.get(url).header("Authorization", &authorization).call(),
        }
        .map_err(unreachable)?;
        read_answer(response)
    }

    /// The access token in memory, or a new one for the stored refresh token.
    fn fresh_access_token(&self) -> Result<String, CloudError> {
        let mut access_token = self.access_token.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(access_token) = access_token.as_ref()
            && access_token.expires_at > Instant::now() + EXPIRY_MARGIN
        {
            return Ok(access_token.token.clone());
        }
        let stored_account = StoredAccount::load(&self.account_path)?.ok_or(CloudError::SignedOut)?;
        let token_answer = match refresh(&self.agent, &self.auth_base_url, CLIENT_ID, &stored_account.refresh_token) {
            Ok(token_answer) => token_answer,
            Err(CloudError::SignedOut) => {
                // The refresh token has expired or was revoked: the account
                // is signed out, and the settings window must say so.
                StoredAccount::delete(&self.account_path)?;
                return Err(CloudError::SignedOut);
            }
            Err(cloud_error) => return Err(cloud_error),
        };
        if let Some(rotated_refresh_token) = &token_answer.refresh_token {
            StoredAccount { refresh_token: rotated_refresh_token.clone(), ..stored_account }
                .save(&self.account_path)?;
        }
        *access_token = Some(AccessToken {
            token: token_answer.access_token.clone(),
            expires_at: Instant::now() + Duration::from_secs(token_answer.expires_in),
        });
        Ok(token_answer.access_token)
    }

    fn keep_access_token(&self, token_answer: &TokenAnswer) {
        *self.access_token.lock().unwrap_or_else(PoisonError::into_inner) = Some(AccessToken {
            token: token_answer.access_token.clone(),
            expires_at: Instant::now() + Duration::from_secs(token_answer.expires_in),
        });
    }
}

fn unreachable(error: ureq::Error) -> CloudError {
    CloudError::Other(format!("Cyrano's server cannot be reached: {error}"))
}

#[cfg(test)]
mod tests {
    use cyrano_cloud_protocol::{Plan, Platform};
    use semver::Version;

    use super::*;
    use crate::test_server::TestServer;

    #[test]
    fn a_call_gives_the_servers_answer() {
        // Setup mocks
        let account_json = r#"{"email":"maria@example.com","plan":"beta","period":"2026-12","allowance_micro_usd":5000000,"usage_micro_usd":1250000}"#;
        let test_server = TestServer::start(vec![
            (200, r#"{"access_token":"access-1","expires_in":3600,"token_type":"Bearer"}"#.to_string()),
            (200, account_json.to_string()),
        ]);

        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            test_server.base_url.clone(),
            test_server.base_url.clone(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        let account = cloud_client.account();

        // Verify
        assert_eq!(
            account,
            Ok(Account {
                email: "maria@example.com".to_string(),
                plan: Plan::Beta,
                period: "2026-12".to_string(),
                allowance_micro_usd: 5_000_000,
                usage_micro_usd: 1_250_000,
            })
        );
    }

    #[test]
    fn a_call_sends_the_access_token_that_the_stored_refresh_token_gives() {
        // Setup mocks
        let test_server = TestServer::start(vec![
            (200, r#"{"access_token":"access-1","expires_in":3600,"token_type":"Bearer"}"#.to_string()),
            (402, r#"{"error":"no_plan"}"#.to_string()),
        ]);

        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            test_server.base_url.clone(),
            test_server.base_url.clone(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        let _ = cloud_client.account();

        // Verify
        let requests = test_server.requests();
        assert!(requests[0].starts_with("POST /oauth2/token "));
        assert!(requests[0].contains("grant_type=refresh_token"));
        assert!(requests[0].contains("refresh_token=refresh-1"));
        assert!(requests[1].starts_with("GET /v1/account "));
        assert!(requests[1].to_ascii_lowercase().contains("authorization: bearer access-1"));
    }

    #[test]
    fn a_call_whose_access_token_the_server_refuses_is_sent_again_with_a_fresh_one() {
        // Setup mocks
        let test_server = TestServer::start(vec![
            (200, r#"{"access_token":"access-1","expires_in":3600,"token_type":"Bearer"}"#.to_string()),
            (401, r#"{"error":"unauthorized"}"#.to_string()),
            (200, r#"{"access_token":"access-2","expires_in":3600,"token_type":"Bearer"}"#.to_string()),
            (402, r#"{"error":"no_plan"}"#.to_string()),
        ]);

        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            test_server.base_url.clone(),
            test_server.base_url.clone(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        let _ = cloud_client.account();

        // Verify
        let requests = test_server.requests();
        assert!(requests[2].starts_with("POST /oauth2/token "));
        assert!(requests[3].starts_with("GET /v1/account "));
        assert!(requests[3].to_ascii_lowercase().contains("authorization: bearer access-2"));
    }

    #[test]
    fn a_call_names_the_desktop_app_its_version_and_its_platform_in_its_user_agent() {
        // Setup mocks
        let test_server = TestServer::start(vec![
            (200, r#"{"access_token":"access-1","expires_in":3600,"token_type":"Bearer"}"#.to_string()),
            (402, r#"{"error":"no_plan"}"#.to_string()),
        ]);

        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            test_server.base_url.clone(),
            test_server.base_url.clone(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Linux },
        );

        // Exercise
        let _ = cloud_client.account();

        // Verify
        let requests = test_server.requests();
        assert!(requests[1].to_ascii_lowercase().contains("user-agent: cyrano/0.2.0 (linux)\r\n"));
    }

    #[test]
    fn reporting_a_streams_usage_posts_its_seconds_and_takes_the_empty_answer() {
        // Setup mocks
        let test_server = TestServer::start(vec![
            (200, r#"{"access_token":"access-1","expires_in":3600,"token_type":"Bearer"}"#.to_string()),
            (204, String::new()),
        ]);

        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            test_server.base_url.clone(),
            test_server.base_url.clone(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        let reported = cloud_client.report_transcription_stream_usage(&TranscriptionStreamUsage {
            stream_id: "3f0c2a5e-8b1d-4e7a-9c64-5d2f1a0b7e93".parse().unwrap(),
            seconds: 21,
        });

        // Verify
        assert_eq!(reported, Ok(()));
        let requests = test_server.requests();
        assert!(requests[1].starts_with("POST /v1/transcription-streams/usage "));
        let (_head, body) = requests[1].split_once("\r\n\r\n").unwrap();
        assert_eq!(
            serde_json::from_str::<TranscriptionStreamUsage>(body).unwrap(),
            TranscriptionStreamUsage {
                stream_id: "3f0c2a5e-8b1d-4e7a-9c64-5d2f1a0b7e93".parse().unwrap(),
                seconds: 21
            }
        );
    }

    #[test]
    fn ending_a_conversation_posts_its_id_and_takes_the_empty_answer() {
        // Setup mocks
        let test_server = TestServer::start(vec![
            (200, r#"{"access_token":"access-1","expires_in":3600,"token_type":"Bearer"}"#.to_string()),
            (204, String::new()),
        ]);

        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            test_server.base_url.clone(),
            test_server.base_url.clone(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        let ended = cloud_client.end_conversation(&EndConversationRequest {
            response_ids: vec!["resp_1".to_string(), "resp_2".to_string()],
        });

        // Verify
        assert_eq!(ended, Ok(()));
        let requests = test_server.requests();
        assert!(requests[1].starts_with("POST /v1/conversations/end "));
        let (_head, body) = requests[1].split_once("\r\n\r\n").unwrap();
        assert_eq!(
            serde_json::from_str::<EndConversationRequest>(body).unwrap(),
            EndConversationRequest { response_ids: vec!["resp_1".to_string(), "resp_2".to_string()] }
        );
    }

    #[test]
    fn without_a_stored_account_a_call_is_signed_out() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        let cloud_client = CloudClient::new(
            "http://127.0.0.1:9".to_string(),
            "http://127.0.0.1:9".to_string(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        let account = cloud_client.account();

        // Verify
        assert_eq!(account, Err(CloudError::SignedOut));
    }

    #[test]
    fn a_refused_refresh_token_signs_the_account_out() {
        // Setup mocks
        let test_server = TestServer::start(vec![(400, r#"{"error":"invalid_grant"}"#.to_string())]);

        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            test_server.base_url.clone(),
            test_server.base_url.clone(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        let account = cloud_client.account();

        // Verify
        assert_eq!(account, Err(CloudError::SignedOut));
        assert_eq!(cloud_client.signed_in_email(), Ok(None));
    }

    #[test]
    fn signing_out_forgets_the_account() {
        // Setup SUT
        let temporary_directory = tempfile::tempdir().unwrap();
        let account_path = temporary_directory.path().join("account.json");
        StoredAccount { email: "maria@example.com".to_string(), refresh_token: "refresh-1".to_string() }
            .save(&account_path)
            .unwrap();
        let cloud_client = CloudClient::new(
            "http://127.0.0.1:9".to_string(),
            "http://127.0.0.1:9".to_string(),
            account_path,
            &DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos },
        );

        // Exercise
        cloud_client.sign_out().unwrap();

        // Verify
        assert_eq!(cloud_client.signed_in_email(), Ok(None));
    }
}
