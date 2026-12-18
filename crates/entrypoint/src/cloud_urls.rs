use cyrano_configuration::{DevelopmentServerUrls, has_loopback_host};

/// Where Cyrano's server and its sign-in pages are: production's, unless a
/// build with the feature `development-server-urls` takes others from the
/// environment, for development and testing (see [`DevelopmentServerUrls`]).
/// A build without it, as every release is, reads no URL from the environment.
///
/// With the feature, a URL must be `https://`, of any host, or plain `http://`
/// only to this computer, as for the fake server of the install tests: the
/// server receives every screenshot and the account's access token, which
/// would otherwise be readable on the network. Any other URL is an error,
/// never ignored, lest the desktop app reach production while its developer
/// thinks it reaches their server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CloudUrls {
    /// The API's base URL, without a trailing slash.
    pub(crate) api_base_url: String,
    /// The sign-in pages' base URL, without a trailing slash.
    pub(crate) auth_base_url: String,
}

impl CloudUrls {
    pub(crate) const PRODUCTION_API_BASE_URL: &str = "https://api.cyrano.help";
    pub(crate) const PRODUCTION_AUTH_BASE_URL: &str = "https://auth.cyrano.help";

    /// Production's URLs, or those that the environment gives in a build with
    /// the feature `development-server-urls`.
    pub(crate) fn read() -> Result<CloudUrls, String> {
        CloudUrls::of_development_server_urls(DevelopmentServerUrls::read())
    }

    /// The URLs given, where not blank, else production's.
    pub(crate) fn of_development_server_urls(
        development_server_urls: DevelopmentServerUrls,
    ) -> Result<CloudUrls, String> {
        Ok(CloudUrls {
            api_base_url: base_url(
                DevelopmentServerUrls::API_BASE_URL_VARIABLE,
                development_server_urls.api_base_url,
                Self::PRODUCTION_API_BASE_URL,
            )?,
            auth_base_url: base_url(
                DevelopmentServerUrls::AUTH_BASE_URL_VARIABLE,
                development_server_urls.auth_base_url,
                Self::PRODUCTION_AUTH_BASE_URL,
            )?,
        })
    }
}

fn base_url(variable: &str, value: Option<String>, production_url: &str) -> Result<String, String> {
    let Some(value) = value.filter(|value| !value.trim().is_empty()) else {
        return Ok(production_url.to_string());
    };
    let url = value.trim().trim_end_matches('/');
    if url.starts_with("https://") || (url.starts_with("http://") && has_loopback_host(url)) {
        Ok(url.to_string())
    } else if url.starts_with("http://") {
        Err(format!("{variable} must be an https URL, or an http URL of this computer, not {url:?}"))
    } else {
        Err(format!("{variable} must be an http or https URL, not {url:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_the_environments_urls_the_urls_are_productions() {
        // Exercise
        let cloud_urls =
            CloudUrls::of_development_server_urls(DevelopmentServerUrls { api_base_url: None, auth_base_url: None });

        // Verify
        assert_eq!(
            cloud_urls,
            Ok(CloudUrls {
                api_base_url: "https://api.cyrano.help".to_string(),
                auth_base_url: "https://auth.cyrano.help".to_string(),
            })
        );
    }

    #[test]
    fn a_blank_url_of_the_environment_is_productions() {
        // Exercise
        let cloud_urls = CloudUrls::of_development_server_urls(DevelopmentServerUrls {
            api_base_url: Some(" ".to_string()),
            auth_base_url: None,
        });

        // Verify
        assert_eq!(cloud_urls.map(|cloud_urls| cloud_urls.api_base_url), Ok("https://api.cyrano.help".to_string()));
    }

    #[test]
    fn a_url_of_the_environment_replaces_its_url_without_the_trailing_slash() {
        // Exercise
        let cloud_urls = CloudUrls::of_development_server_urls(DevelopmentServerUrls {
            api_base_url: Some("https://localhost:8787/".to_string()),
            auth_base_url: None,
        });

        // Verify
        assert_eq!(cloud_urls.map(|cloud_urls| cloud_urls.api_base_url), Ok("https://localhost:8787".to_string()));
    }

    #[test]
    fn an_https_url_of_the_environment_on_another_computer_replaces_its_url() {
        // Exercise
        let cloud_urls = CloudUrls::of_development_server_urls(DevelopmentServerUrls {
            api_base_url: None,
            auth_base_url: Some("https://auth.example.org/".to_string()),
        });

        // Verify
        assert_eq!(cloud_urls.map(|cloud_urls| cloud_urls.auth_base_url), Ok("https://auth.example.org".to_string()));
    }

    #[test]
    fn an_http_url_of_the_environment_on_this_computer_replaces_its_url() {
        // Exercise
        let cloud_urls = CloudUrls::of_development_server_urls(DevelopmentServerUrls {
            api_base_url: Some("http://127.0.0.1:8787".to_string()),
            auth_base_url: None,
        });

        // Verify
        assert_eq!(cloud_urls.map(|cloud_urls| cloud_urls.api_base_url), Ok("http://127.0.0.1:8787".to_string()));
    }

    #[test]
    fn an_http_url_of_the_environment_on_another_computer_is_an_error() {
        // Exercise
        let cloud_urls = CloudUrls::of_development_server_urls(DevelopmentServerUrls {
            api_base_url: None,
            auth_base_url: Some("http://auth.example.org".to_string()),
        });

        // Verify
        assert_eq!(
            cloud_urls,
            Err("CYRANO_AUTH_BASE_URL must be an https URL, or an http URL of this computer, not \
                 \"http://auth.example.org\""
                .to_string())
        );
    }

    #[test]
    fn a_url_of_the_environment_that_is_not_http_is_an_error() {
        // Exercise
        let cloud_urls = CloudUrls::of_development_server_urls(DevelopmentServerUrls {
            api_base_url: None,
            auth_base_url: Some("auth.example".to_string()),
        });

        // Verify
        assert_eq!(
            cloud_urls,
            Err("CYRANO_AUTH_BASE_URL must be an http or https URL, not \"auth.example\"".to_string())
        );
    }
}
