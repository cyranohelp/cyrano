use cyrano_configuration::RelayUrl;

/// For development and testing: another relay server, such as
/// `ws://localhost:8787` of `mise run relay-server:dev`. Unlike the URLs of
/// Cyrano's server, every build takes a relay server of any host here: the
/// configuration file's `relay_url` may already name one, and a relay server
/// reads nothing of the sealed room messages and pairing payloads it passes.
const RELAY_URL_VARIABLE: &str = "CYRANO_RELAY_URL";

/// The relay server through which the desktop app pairs with helpers and opens
/// remote support sessions: the environment variable's, if set, else
/// `configured_relay_url`, else Cyrano's.
pub(crate) fn relay_url(configured_relay_url: Option<RelayUrl>) -> Result<RelayUrl, String> {
    relay_url_of_variable(std::env::var(RELAY_URL_VARIABLE).ok(), configured_relay_url)
}

fn relay_url_of_variable(variable: Option<String>, configured_relay_url: Option<RelayUrl>) -> Result<RelayUrl, String> {
    match variable.filter(|variable| !variable.trim().is_empty()) {
        Some(variable) => RelayUrl::try_from(variable).map_err(|error| format!("{RELAY_URL_VARIABLE}: {error}")),
        None => Ok(configured_relay_url.unwrap_or_default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_variable_replaces_the_configured_relay_server() {
        // Setup SUT
        let configured_relay_url = RelayUrl::try_from("wss://relay.example.org".to_string()).unwrap();

        // Exercise
        let relay_url = relay_url_of_variable(Some("ws://localhost:8787".to_string()), Some(configured_relay_url));

        // Verify
        assert_eq!(relay_url.map(String::from), Ok("ws://localhost:8787".to_string()));
    }

    #[test]
    fn without_the_variable_or_a_configured_one_the_relay_server_is_cyranos() {
        // Exercise
        let relay_url = relay_url_of_variable(None, None);

        // Verify
        assert_eq!(relay_url.map(String::from), Ok("wss://relay.cyrano.help".to_string()));
    }

    #[test]
    fn a_variable_that_is_not_a_websocket_url_is_an_error() {
        // Exercise and verify
        assert!(relay_url_of_variable(Some("localhost:8787".to_string()), None).is_err());
    }
}
