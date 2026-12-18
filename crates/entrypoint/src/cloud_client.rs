use std::path::Path;

use cyrano_cloud_client::{CloudClient, DesktopAppUserAgent};
use cyrano_configuration::ConfigurationDirectory;
use semver::Version;

use crate::cloud_urls::CloudUrls;
use crate::platform::PLATFORM;

/// The client of Cyrano's server, at the URLs of the environment, if it
/// overrides them, and with the account kept under `home`.
pub(crate) fn cloud_client(home: &Path) -> Result<CloudClient, String> {
    let cloud_urls = CloudUrls::read()?;
    let account_path = ConfigurationDirectory::of_home(home).account_file();
    // Cargo takes only semantic versions.
    let version = Version::parse(env!("CARGO_PKG_VERSION")).expect("the package's version is semantic");
    let desktop_app_user_agent = DesktopAppUserAgent { version, platform: PLATFORM };
    Ok(CloudClient::new(cloud_urls.api_base_url, cloud_urls.auth_base_url, account_path, &desktop_app_user_agent))
}
