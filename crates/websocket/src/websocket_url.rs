use std::fmt;
use std::net::{Ipv4Addr, Ipv6Addr};

/// The URL of a WebSocket that the desktop app may open: `wss://`, or
/// `ws://` to a loopback host, `localhost`, `127.0.0.0/8` or `[::1]`, where
/// nothing leaves the computer, as for a local relay server or the fake
/// server of the smoke test. A plain WebSocket to any other host would carry
/// credentials, recordings and room messages readable on the network, so no
/// URL, from the configuration, the environment or Cyrano's server, opens
/// one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebSocketUrl {
    url: String,
    /// The host to connect to, an IPv6 address without its brackets.
    host: String,
    port: u16,
    uses_tls: bool,
}

impl WebSocketUrl {
    pub fn as_str(&self) -> &str {
        &self.url
    }

    pub(crate) fn host(&self) -> &str {
        &self.host
    }

    pub(crate) fn port(&self) -> u16 {
        self.port
    }

    pub(crate) fn uses_tls(&self) -> bool {
        self.uses_tls
    }
}

impl TryFrom<&str> for WebSocketUrl {
    type Error = String;

    fn try_from(url: &str) -> Result<WebSocketUrl, String> {
        let (uses_tls, after_scheme) = match (url.strip_prefix("wss://"), url.strip_prefix("ws://")) {
            (Some(after_scheme), _) => (true, after_scheme),
            (None, Some(after_scheme)) => (false, after_scheme),
            (None, None) => return Err(format!("{url:?} is not a WebSocket URL")),
        };
        let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or_default();
        // The desktop app's URLs carry no user information, and a host after
        // an `@` could pass for the loopback one before it.
        if authority.contains('@') {
            return Err(format!("the WebSocket URL {url:?} has user information"));
        }
        let (host, port) =
            host_and_port(authority).ok_or_else(|| format!("the WebSocket URL {url:?} has no valid host and port"))?;
        let port = port.unwrap_or(if uses_tls { 443 } else { 80 });
        if !uses_tls && !is_loopback_host(host) {
            return Err(format!(
                "the WebSocket URL {url:?} is plain ws:// to a host other than this computer: use wss://"
            ));
        }
        Ok(WebSocketUrl { url: url.to_string(), host: host.to_string(), port, uses_tls })
    }
}

impl fmt::Display for WebSocketUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.url)
    }
}

/// The host of `authority`, an IPv6 address without its brackets, and its
/// port, if it has one: `None` if it has no host or an invalid port.
fn host_and_port(authority: &str) -> Option<(&str, Option<u16>)> {
    let (host, port) = match authority.strip_prefix('[') {
        Some(bracketed) => {
            let (host, after_host) = bracketed.split_once(']')?;
            match after_host {
                "" => (host, None),
                after_host => (host, Some(after_host.strip_prefix(':')?)),
            }
        }
        None => match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        },
    };
    if host.is_empty() {
        return None;
    }
    match port {
        Some(port) => Some((host, Some(port.parse().ok()?))),
        None => Some((host, None)),
    }
}

/// Whether `host` is this computer's: `localhost`, `127.0.0.0/8` or `::1`.
fn is_loopback_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host.parse::<Ipv4Addr>().is_ok_and(|address| address.is_loopback())
        || host.parse::<Ipv6Addr>().is_ok_and(|address| address.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wss_url_takes_the_port_of_tls() {
        // Exercise
        let websocket_url = WebSocketUrl::try_from("wss://relay.cyrano.help").unwrap();

        // Verify
        assert_eq!(
            (websocket_url.host(), websocket_url.port(), websocket_url.uses_tls()),
            ("relay.cyrano.help", 443, true)
        );
    }

    #[test]
    fn a_wss_url_keeps_its_port_and_path() {
        // Exercise
        let websocket_url = WebSocketUrl::try_from("wss://api.openai.com:8443/v1/realtime?model=a").unwrap();

        // Verify
        assert_eq!(
            (websocket_url.as_str(), websocket_url.host(), websocket_url.port()),
            ("wss://api.openai.com:8443/v1/realtime?model=a", "api.openai.com", 8443)
        );
    }

    #[test]
    fn a_ws_url_to_a_loopback_host_is_accepted() {
        // Exercise
        let websocket_urls =
            ["ws://localhost:8787", "ws://127.0.0.1:8787/realtime", "ws://127.10.0.1/", "ws://[::1]:8787"]
                .map(|url| WebSocketUrl::try_from(url).map(|websocket_url| websocket_url.uses_tls()));

        // Verify
        assert_eq!(websocket_urls, [Ok(false), Ok(false), Ok(false), Ok(false)]);
    }

    #[test]
    fn an_ipv6_host_loses_its_brackets() {
        // Exercise
        let websocket_url = WebSocketUrl::try_from("ws://[::1]:8787/").unwrap();

        // Verify
        assert_eq!((websocket_url.host(), websocket_url.port()), ("::1", 8787));
    }

    #[test]
    fn a_ws_url_to_another_host_is_refused() {
        // Exercise
        let websocket_urls = [
            "ws://relay.cyrano.help",
            "ws://192.168.1.10:8787",
            "ws://[2001:db8::1]:8787",
            "ws://localhost.example.org",
            "ws://127.0.0.1.example.org",
        ]
        .map(|url| WebSocketUrl::try_from(url).is_err());

        // Verify
        assert_eq!(websocket_urls, [true, true, true, true, true]);
    }

    #[test]
    fn a_ws_url_with_user_information_is_refused() {
        // Exercise and verify
        assert!(WebSocketUrl::try_from("ws://127.0.0.1@relay.example.org/").is_err());
    }

    #[test]
    fn a_url_of_another_scheme_is_refused() {
        // Exercise and verify
        assert!(WebSocketUrl::try_from("https://relay.cyrano.help").is_err());
    }

    #[test]
    fn a_url_without_a_host_is_refused() {
        // Exercise and verify
        assert!(WebSocketUrl::try_from("wss:///realtime").is_err());
    }

    #[test]
    fn a_url_with_an_invalid_port_is_refused() {
        // Exercise and verify
        assert!(WebSocketUrl::try_from("wss://relay.cyrano.help:port").is_err());
    }
}
