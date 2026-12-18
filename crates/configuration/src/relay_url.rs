use std::fmt;

use serde::{Deserialize, Serialize};

use crate::has_loopback_host;

/// The WebSocket URL of the relay server through which the desktop app
/// pairs with helpers and holds remote support sessions, such as
/// `wss://relay.cyrano.help`, kept without a trailing slash: `wss://`, or
/// `ws://` only to a relay server on this computer.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct RelayUrl(String);

impl RelayUrl {
    /// The relay server that Cyrano hosts for everyone.
    const PRODUCTION: &str = "wss://relay.cyrano.help";

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for RelayUrl {
    fn default() -> Self {
        RelayUrl(RelayUrl::PRODUCTION.to_string())
    }
}

impl TryFrom<String> for RelayUrl {
    type Error = String;

    fn try_from(text: String) -> Result<RelayUrl, String> {
        let url = text.trim().trim_end_matches('/');
        let host = url.strip_prefix("wss://").or_else(|| url.strip_prefix("ws://"));
        match host {
            Some(host) if !host.is_empty() && (url.starts_with("wss://") || has_loopback_host(url)) => {
                Ok(RelayUrl(url.to_string()))
            }
            Some(host) if !host.is_empty() => {
                Err(format!("the relay server's URL {text:?} is plain ws:// to another computer: use wss://"))
            }
            Some(_) | None => Err(format!("the relay server's URL {text:?} is not a ws or wss URL")),
        }
    }
}

impl From<RelayUrl> for String {
    fn from(relay_url: RelayUrl) -> String {
        relay_url.0
    }
}

impl fmt::Display for RelayUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wss_url_is_kept_without_its_trailing_slash() {
        // Exercise
        let relay_url = RelayUrl::try_from("wss://relay.example.org/".to_string());

        // Verify
        assert_eq!(relay_url.map(String::from), Ok("wss://relay.example.org".to_string()));
    }

    #[test]
    fn a_local_ws_url_is_accepted() {
        // Exercise
        let relay_url = RelayUrl::try_from("ws://localhost:8787".to_string());

        // Verify
        assert_eq!(relay_url.map(String::from), Ok("ws://localhost:8787".to_string()));
    }

    #[test]
    fn a_ws_url_to_another_computer_is_an_error() {
        // Exercise and verify
        assert!(RelayUrl::try_from("ws://relay.example.org".to_string()).is_err());
    }

    #[test]
    fn an_https_url_is_an_error() {
        // Exercise and verify
        assert!(RelayUrl::try_from("https://relay.example.org".to_string()).is_err());
    }

    #[test]
    fn a_url_without_a_host_is_an_error() {
        // Exercise and verify
        assert!(RelayUrl::try_from("wss://".to_string()).is_err());
    }
}
