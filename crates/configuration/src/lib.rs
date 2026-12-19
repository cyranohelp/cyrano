//! The configuration: the file that the user, or whoever helps him, writes
//! with the settings window or by hand, and the validated configuration the
//! entrypoint reads from it at start, with the provider options of each AI
//! provider reached with a provider key; the guidance instructions' file, the
//! provider keys and the support keys in the keychain, and the helpers file;
//! and, in a development build, the server's URLs of the environment.

mod ai_provider;
mod configuration;
mod configuration_directory;
mod configuration_file;
#[cfg(target_os = "linux")]
mod default_keychain_collection;
#[cfg(target_os = "linux")]
mod default_keychain_collection_label;
mod development_server_urls;
mod guidance_instructions;
mod has_loopback_host;
mod helpers;
mod keychain_entry;
mod keyed_ai_provider;
mod language;
mod language_preference;
mod memory_period;
mod provider_key;
mod provider_options;
mod relay_url;
mod shortcuts;
mod stored_support_key;
mod update_installation;

pub use ai_provider::AiProvider;
pub use configuration::Configuration;
pub use configuration_directory::ConfigurationDirectory;
pub use configuration_file::ConfigurationFile;
pub use development_server_urls::DevelopmentServerUrls;
pub use guidance_instructions::GuidanceInstructions;
pub use has_loopback_host::has_loopback_host;
pub use helpers::helper_id::HelperId;
pub use helpers::helper_record::HelperRecord;
pub use helpers::helpers_file::HelpersFile;
pub use helpers::shown_name::ShownName;
pub use helpers::user_profile::UserProfile;
pub use keyed_ai_provider::KeyedAiProvider;
pub use language::Language;
pub use language_preference::LanguagePreference;
pub use memory_period::MemoryPeriod;
pub use provider_key::ProviderKey;
pub use provider_options::gemini_options::GeminiOptions;
pub use provider_options::gemini_voice::GeminiVoice;
pub use provider_options::openai_options::OpenAiOptions;
pub use provider_options::openai_voice::OpenAiVoice;
pub use provider_options::reasoning_level::ReasoningLevel;
pub use relay_url::RelayUrl;
pub use shortcuts::shortcut::Shortcut;
pub use shortcuts::shortcut_mode::ShortcutMode;
pub use stored_support_key::StoredSupportKey;
pub use update_installation::UpdateInstallation;
