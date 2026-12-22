use semver::Version;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error as DeserializerError;

use crate::Platform;

/// The longest version that [`DesktopAppUserAgent::parse`] takes: the header
/// comes from anyone, and the server records the version.
const MAXIMUM_VERSION_LENGTH: usize = 32;

/// The desktop app's `User-Agent` header, which it sends with every request:
/// `cyrano/<version> (<platform>)`, such as `cyrano/0.2.0 (macos)`. The
/// server records it, to know which desktop apps are in use, and refuses a desktop app
/// older than the oldest it serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesktopAppUserAgent {
    /// The desktop app's version, a semantic version of at most 32 characters.
    pub version: Version,
    pub platform: Platform,
}

impl DesktopAppUserAgent {
    pub fn header_value(&self) -> String {
        let platform_name = match self.platform {
            Platform::Macos => "macos",
            Platform::Linux => "linux",
            Platform::Windows => "windows",
        };
        format!("cyrano/{} ({platform_name})", self.version)
    }

    /// The desktop app's user agent in `header_value`, or `None` for any other,
    /// such as a browser's.
    pub fn parse(header_value: &str) -> Option<DesktopAppUserAgent> {
        let (version_text, platform_part) = header_value.strip_prefix("cyrano/")?.split_once(" (")?;
        let platform_name = platform_part.strip_suffix(')')?;
        if version_text.len() > MAXIMUM_VERSION_LENGTH {
            return None;
        }
        let version = Version::parse(version_text).ok()?;
        // The platform's own names on the wire, as its requests carry it.
        let platform =
            Platform::deserialize(IntoDeserializer::<DeserializerError>::into_deserializer(platform_name)).ok()?;
        Some(DesktopAppUserAgent { version, platform })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_names_the_desktop_app_its_version_and_its_platform() {
        // Setup SUT
        let desktop_app_user_agent = DesktopAppUserAgent { version: Version::new(0, 2, 0), platform: Platform::Macos };

        // Exercise and verify
        assert_eq!(desktop_app_user_agent.header_value(), "cyrano/0.2.0 (macos)");
    }

    #[test]
    fn the_header_of_each_platform_parses_back_into_its_user_agent() {
        for platform in [Platform::Macos, Platform::Linux, Platform::Windows] {
            // Setup SUT
            let desktop_app_user_agent = DesktopAppUserAgent { version: Version::new(1, 10, 3), platform };

            // Exercise
            let parsed = DesktopAppUserAgent::parse(&desktop_app_user_agent.header_value());

            // Verify
            assert_eq!(parsed, Some(desktop_app_user_agent));
        }
    }

    #[test]
    fn a_browsers_user_agent_is_not_the_desktop_apps() {
        // Exercise and verify
        assert_eq!(DesktopAppUserAgent::parse("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"), None);
    }

    #[test]
    fn an_unknown_platform_is_not_the_desktop_apps() {
        // Exercise and verify
        assert_eq!(DesktopAppUserAgent::parse("cyrano/0.2.0 (freebsd)"), None);
    }

    #[test]
    fn a_version_with_other_characters_is_refused() {
        // Exercise and verify
        assert_eq!(DesktopAppUserAgent::parse("cyrano/0.2.0;drop (macos)"), None);
    }

    #[test]
    fn a_version_that_is_not_semantic_is_refused() {
        // Exercise and verify
        assert_eq!(DesktopAppUserAgent::parse("cyrano/0.2 (macos)"), None);
    }

    #[test]
    fn a_version_longer_than_the_maximum_is_refused() {
        // Exercise
        let header_value = format!("cyrano/1.0.0-{} (linux)", "a".repeat(MAXIMUM_VERSION_LENGTH));

        // Verify
        assert_eq!(DesktopAppUserAgent::parse(&header_value), None);
    }
}
