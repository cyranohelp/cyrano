use crate::text::SettingsText;
use crate::widgets::LineIcon;

/// One page of the window, chosen in the sidebar. The window shows one at a
/// time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsPage {
    #[default]
    AiProvider,
    Preferences,
    /// For how long the memory keeps each AI support session, and what it
    /// remembers.
    Memory,
    /// The helpers of remote support sessions: "Supporto remoto".
    Helpers,
    /// Only on a system with permissions to grant.
    Permissions,
    Advanced,
}

impl SettingsPage {
    /// In the sidebar's order.
    pub const ALL: [SettingsPage; 6] = [
        SettingsPage::AiProvider,
        SettingsPage::Preferences,
        SettingsPage::Memory,
        SettingsPage::Helpers,
        SettingsPage::Permissions,
        SettingsPage::Advanced,
    ];

    pub(crate) fn title(self, text: &SettingsText) -> &'static str {
        match self {
            SettingsPage::AiProvider => text.ai_provider.title,
            SettingsPage::Preferences => text.preferences.title,
            SettingsPage::Memory => text.memory.title,
            SettingsPage::Helpers => text.helpers.title,
            SettingsPage::Permissions => text.permissions.title,
            SettingsPage::Advanced => text.advanced.title,
        }
    }

    /// The sentence under the page's title, of the pages that have one.
    pub(crate) fn description(self, text: &SettingsText) -> Option<&'static str> {
        match self {
            SettingsPage::Memory => Some(text.memory.description),
            SettingsPage::AiProvider
            | SettingsPage::Preferences
            | SettingsPage::Helpers
            | SettingsPage::Permissions
            | SettingsPage::Advanced => None,
        }
    }

    /// Whether the page edits the configuration, which its save bar saves.
    pub(crate) fn has_save_bar(self) -> bool {
        match self {
            SettingsPage::AiProvider | SettingsPage::Preferences | SettingsPage::Memory | SettingsPage::Advanced => {
                true
            }
            SettingsPage::Helpers | SettingsPage::Permissions => false,
        }
    }

    pub(crate) fn icon(self) -> LineIcon {
        match self {
            SettingsPage::AiProvider => LineIcon::Key,
            SettingsPage::Preferences => LineIcon::Sliders,
            SettingsPage::Memory => LineIcon::History,
            SettingsPage::Helpers => LineIcon::People,
            SettingsPage::Permissions => LineIcon::Shield,
            SettingsPage::Advanced => LineIcon::Cog,
        }
    }
}
