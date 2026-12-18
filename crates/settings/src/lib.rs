//! The settings window: the user, or whoever helps him, chooses the AI
//! provider, edits the configuration, sees and forgets what the memory
//! holds, grants the permissions, writes the additional instructions, and adds, edits and removes the helpers and pairs
//! with each to give them their support key; and the setup wizard, which does
//! the first of these on the first start. Both have the desktop app's look and
//! speak the user's language. They never import the cloud client, the network,
//! the system's permissions or its start at login, nor the support protocol:
//! the entrypoint hands them [`SettingsWindowCapabilities`] and [`SetupWizardCapabilities`].

mod account;
mod ai_provider_tiles;
mod background_call;
mod helpers;
mod memory_state;
mod native_window;
mod pages;
mod permission;
mod preferences;
mod provider_key;
mod provider_options;
mod run_settings_window;
mod save_bar;
mod save_outcome;
mod settings_app;
mod settings_form;
mod settings_page;
mod settings_style;
mod settings_theme;
mod settings_window_capabilities;
mod settings_window_outcome;
mod setup;
mod sidebar;
mod sidebar_logo;
mod start_at_login;
mod start_at_login_field;
mod start_at_login_problem;
mod text;
mod widgets;
mod window_chrome;

pub use account::account_plan::AccountPlan;
pub use account::account_problem::AccountProblem;
pub use account::account_status::AccountStatus;
pub use account::cloud_account::CloudAccount;
pub use helpers::helper::Helper;
pub use helpers::helper_list::HelperList;
pub use helpers::pairing::Pairing;
pub use helpers::pairing_progress::PairingProgress;
pub use native_window::settings_window_request::SettingsWindowRequest;
pub use permission::microphone_permission::MicrophonePermission;
pub use permission::microphone_test::MicrophoneTest;
pub use permission::permissions::Permissions;
pub use permission::portal_permissions::PortalPermissions;
pub use permission::screen_sharing::ScreenSharing;
pub use preferences::bound_triggers::BoundTriggers;
pub use provider_key::provider_key_check::ProviderKeyCheck;
pub use provider_key::provider_key_verdict::ProviderKeyVerdict;
pub use provider_options::sampled_voice::SampledVoice;
pub use provider_options::voice_sample::VoiceSample;
pub use provider_options::voice_sample_reader::VoiceSampleReader;
pub use run_settings_window::run_settings_window;
pub use settings_page::SettingsPage;
pub use settings_window_capabilities::SettingsWindowCapabilities;
pub use settings_window_outcome::SettingsWindowOutcome;
pub use setup::run_setup_wizard::run_setup_wizard;
pub use setup::setup_page::SetupPage;
pub use setup::setup_wizard_capabilities::SetupWizardCapabilities;
pub use setup::setup_wizard_outcome::SetupWizardOutcome;
pub use start_at_login::StartAtLogin;
pub use start_at_login_problem::StartAtLoginProblem;
