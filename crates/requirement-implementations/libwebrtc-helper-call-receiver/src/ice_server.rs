/// The STUN servers of remote support sessions, as the support protocol names
/// them.
const DEFAULT_STUN_URLS: [&str; 2] = ["stun:stun.l.google.com:19302", "stun:stun.cloudflare.com:3478"];

/// A STUN or TURN server that a remote support session's ICE uses to find a path
/// between the two computers.
#[derive(Clone, PartialEq, Eq)]
pub struct IceServer {
    /// `stun:`, `turn:` or `turns:` URLs of the one server.
    pub urls: Vec<String>,
    /// A TURN server's username; empty for STUN.
    pub username: String,
    /// A TURN server's credential; empty for STUN.
    pub credential: String,
}

impl IceServer {
    /// The servers of [`DEFAULT_STUN_URLS`].
    pub fn default_stun_servers() -> Vec<IceServer> {
        vec![IceServer {
            urls: DEFAULT_STUN_URLS.map(str::to_owned).to_vec(),
            username: String::new(),
            credential: String::new(),
        }]
    }
}

impl std::fmt::Debug for IceServer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("IceServer")
            .field("urls", &self.urls)
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}
