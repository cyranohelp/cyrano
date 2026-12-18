use std::net::{Ipv4Addr, Ipv6Addr};

/// Whether `url` names this computer as its host: `localhost`, an address of
/// `127.0.0.0/8`, or `[::1]`. Only such a URL may be plain, `ws://` or
/// `http://`: anywhere else, what the desktop app sends, credentials,
/// recordings and room messages, would be readable on the network. A URL
/// with user information is never one, since a host after its `@` could
/// pass for the loopback one before it.
///
/// `cyrano-websocket` holds the same rule for the WebSockets that it opens:
/// it depends on no workspace crate.
pub fn has_loopback_host(url: &str) -> bool {
    let after_scheme = url.split_once("://").map_or(url, |(_, after_scheme)| after_scheme);
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return false;
    }
    let host = match authority.strip_prefix('[') {
        Some(bracketed) => bracketed.split_once(']').map_or("", |(host, _)| host),
        None => authority.split_once(':').map_or(authority, |(host, _)| host),
    };
    host.eq_ignore_ascii_case("localhost")
        || host.parse::<Ipv4Addr>().is_ok_and(|address| address.is_loopback())
        || host.parse::<Ipv6Addr>().is_ok_and(|address| address.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_of_this_computer_have_a_loopback_host() {
        // Exercise
        let loopback = ["ws://localhost:8787", "http://127.0.0.1:8787/v1", "http://127.10.0.1", "ws://[::1]:8787/"]
            .map(has_loopback_host);

        // Verify
        assert_eq!(loopback, [true, true, true, true]);
    }

    #[test]
    fn urls_of_other_hosts_have_no_loopback_host() {
        // Exercise
        let loopback = [
            "ws://relay.example.org",
            "http://192.168.1.10:8787",
            "http://[2001:db8::1]:8787",
            "ws://localhost.example.org",
            "http://127.0.0.1.example.org",
        ]
        .map(has_loopback_host);

        // Verify
        assert_eq!(loopback, [false, false, false, false, false]);
    }

    #[test]
    fn a_url_with_user_information_has_no_loopback_host() {
        // Exercise and verify
        assert!(!has_loopback_host("http://127.0.0.1@api.example.org/"));
    }
}
