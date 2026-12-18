/// The URLs of Cyrano's server and of its sign-in pages that the environment
/// gives, for development and testing, such as the fake server of the install
/// tests: unchecked, as the environment holds them.
///
/// Only a build with the feature `development-server-urls` reads them. The
/// server receives every screenshot, so in a build without it, as every
/// release is, the variables are ignored and both URLs are `None`: no program
/// that runs as the user can point the desktop app at a listener of its own,
/// choose Cyrano as the AI provider, and receive the screenshots that the
/// desktop app takes with its permission to record the screen. Both the
/// desktop app and its settings window read them here, so that one switch
/// governs both.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevelopmentServerUrls {
    /// The API's base URL.
    pub api_base_url: Option<String>,
    /// The sign-in pages' base URL.
    pub auth_base_url: Option<String>,
}

impl DevelopmentServerUrls {
    pub const API_BASE_URL_VARIABLE: &str = "CYRANO_API_BASE_URL";
    pub const AUTH_BASE_URL_VARIABLE: &str = "CYRANO_AUTH_BASE_URL";

    /// The environment's URLs in a build with the feature
    /// `development-server-urls`, else none, whatever the environment holds.
    pub fn read() -> DevelopmentServerUrls {
        if cfg!(feature = "development-server-urls") {
            DevelopmentServerUrls {
                api_base_url: std::env::var(Self::API_BASE_URL_VARIABLE).ok(),
                auth_base_url: std::env::var(Self::AUTH_BASE_URL_VARIABLE).ok(),
            }
        } else {
            DevelopmentServerUrls::default()
        }
    }
}
