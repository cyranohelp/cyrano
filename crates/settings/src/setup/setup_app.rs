use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use cyrano_configuration::{AiProvider, ConfigurationDirectory};
use cyrano_theme::{TEXT, Typeface};
use eframe::egui::{
    CentralPanel, Context, Frame, Label, Margin, Panel, RichText, TextureHandle, Theme, Ui, ViewportCommand, Visuals,
};

use crate::permission::permissions_state::PermissionsState;
use crate::permission::portal_permissions_state::PortalPermissionsState;
use crate::provider_key::provider_key_checker::{ProviderKeyChecker, ProviderKeyStatus};
use crate::save_outcome::SaveOutcome;
use crate::settings_form::SettingsForm;
use crate::settings_style::settings_style;
use crate::settings_theme::TITLE_SIZE;
use crate::setup::setup_frame::{FOOTER_HEIGHT, FOOTER_HORIZONTAL_MARGIN, HEADER_HEIGHT, HEADER_MARGIN, PAGE_MARGIN};
use crate::setup::setup_page::{PermissionPages, SetupPage};
use crate::sidebar_logo::sidebar_logo;
use crate::text::{SettingsText, SetupWizardText};
use crate::window_chrome::close_control::close_control;
use crate::window_chrome::window_frame::window_frame;
use crate::{MicrophonePermission, ProviderKeyVerdict, SetupWizardCapabilities, SetupWizardOutcome};

/// Between the page's title and its contents.
const TITLE_GAP: f32 = 24.0;
/// The setup wizard's state. Its pages are drawn by the other `setup`
/// modules.
pub(crate) struct SetupApp {
    home: PathBuf,
    configuration_path: PathBuf,
    pub(crate) form: SettingsForm,
    /// The form as it was last loaded or saved.
    pub(crate) saved_form: SettingsForm,
    pub(crate) provider_key_checker: ProviderKeyChecker,
    /// `None` on a system with no permissions to grant.
    pub(crate) permissions: Option<PermissionsState>,
    /// `None` but under Wayland.
    pub(crate) portal_permissions: Option<PortalPermissionsState>,
    pub(crate) page: SetupPage,
    /// The last save, when it failed, which the footer says.
    pub(crate) failed_save: Option<SaveOutcome>,
    pub(crate) logo: TextureHandle,
    configuration_ready: Box<dyn FnMut() + Send>,
    /// How the wizard ended, which `run_setup_wizard` returns.
    outcome: Arc<Mutex<SetupWizardOutcome>>,
}

impl SetupApp {
    /// Loads the files under `home`, and gives `context` the window's look.
    /// The wizard opens on `setup_page`, and writes how it ended to
    /// `outcome`.
    pub(crate) fn new(
        context: &Context,
        home: PathBuf,
        setup_wizard_capabilities: SetupWizardCapabilities,
        setup_page: SetupPage,
        outcome: Arc<Mutex<SetupWizardOutcome>>,
    ) -> Self {
        let SetupWizardCapabilities { provider_key_check, permissions, portal_permissions, configuration_ready } =
            setup_wizard_capabilities;
        context.set_theme(Theme::Dark);
        Typeface::install(context);
        context.set_style_of(Theme::Dark, settings_style());
        let configuration_path = ConfigurationDirectory::of_home(&home).configuration_file();
        // A configuration that cannot be read is replaced by the first save,
        // as in the settings window.
        let (mut form, _configuration_load_failed) = SettingsForm::load(&home, None);
        let saved_form = form.clone();
        // The wizard offers only the AI providers reached with a key.
        if form.configuration_file.ai_provider.unwrap_or_default().keyed().is_none() {
            form.configuration_file.ai_provider = Some(AiProvider::OpenAi);
        }
        let mut setup_app = SetupApp {
            home,
            configuration_path,
            form,
            saved_form,
            provider_key_checker: ProviderKeyChecker::new(provider_key_check),
            permissions: permissions.map(PermissionsState::new),
            portal_permissions: portal_permissions.map(PortalPermissionsState::new),
            page: setup_page,
            failed_save: None,
            logo: sidebar_logo(context),
            configuration_ready,
            outcome,
        };
        setup_app.page = setup_page.opening(setup_app.permission_pages());
        // In the wizard's language, which stays the same while it runs.
        let setup_wizard_text = SetupWizardText::of(setup_app.form.configuration_file.language());
        context.send_viewport_cmd(ViewportCommand::Title(setup_wizard_text.title.to_string()));
        setup_app
    }

    /// The pages that grant the permissions here.
    pub(crate) fn permission_pages(&self) -> PermissionPages {
        match (&self.permissions, &self.portal_permissions) {
            (Some(permissions_state), _) => match permissions_state.screen_recording {
                Some(screen_recording) => PermissionPages::System { screen_recording },
                None => PermissionPages::Microphone,
            },
            (None, Some(_)) => PermissionPages::Portal,
            (None, None) => PermissionPages::Absent,
        }
    }

    /// Saves the form, and says whether it did; the footer says why not.
    fn save(&mut self) -> bool {
        // Every failed save is the footer's to say.
        let save_outcome = self.form.save(&self.configuration_path, &self.home);
        if let SaveOutcome::Saved = save_outcome {
            self.saved_form = self.form.clone();
            self.failed_save = None;
            return true;
        }
        self.failed_save = Some(save_outcome);
        false
    }

    /// Saves the form and goes on to `next_page`, so that what the user
    /// chose stays when Cyrano ends before the first try, as when macOS
    /// quits it for screen recording. The first try needs the desktop app running
    /// with the configuration: the wizard says that it is ready.
    pub(crate) fn go_on(&mut self, next_page: SetupPage) {
        if !self.save() {
            return;
        }
        if next_page == SetupPage::FirstTry {
            (self.configuration_ready)();
        }
        self.page = next_page;
    }

    /// Saves the form, as the restarted desktop app reads only the files, and
    /// ends the wizard, asking the desktop app to restart.
    pub(crate) fn restart(&mut self, context: &Context) {
        if !self.save() {
            return;
        }
        *self.outcome.lock().unwrap_or_else(PoisonError::into_inner) = SetupWizardOutcome::RestartRequested;
        context.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Whether "Avanti" may go on from the current page: with a key that
    /// the provider accepts, or that it could not tell, and with the
    /// microphone granted. Only the restart leaves the page that grants
    /// screen recording.
    fn can_go_on(&mut self, context: &Context) -> bool {
        match self.page {
            SetupPage::AiProvider => {
                let Some(keyed_ai_provider) = self.form.configuration_file.ai_provider.unwrap_or_default().keyed()
                else {
                    return false;
                };
                let Some(provider_key) = self.form.provider_key_field(keyed_ai_provider).provider_key.clone() else {
                    return false;
                };
                matches!(
                    self.provider_key_checker.status(context, keyed_ai_provider, &provider_key),
                    ProviderKeyStatus::Checked(ProviderKeyVerdict::Accepted | ProviderKeyVerdict::Unknown)
                )
            }
            SetupPage::Microphone => self.permissions.as_ref().is_none_or(|permissions_state| {
                permissions_state.permissions.microphone() == MicrophonePermission::Granted
            }),
            SetupPage::PortalPermissions => {
                self.portal_permissions.as_ref().is_none_or(PortalPermissionsState::granted)
            }
            SetupPage::ScreenRecording => false,
            SetupPage::ScreenRecordingGranted | SetupPage::Preferences | SetupPage::FirstTry => true,
        }
    }

    /// The current page's title and contents.
    fn page_contents(&mut self, ui: &mut Ui, text: &SettingsText, setup_wizard_text: &SetupWizardText) {
        let title = match self.page {
            SetupPage::AiProvider => setup_wizard_text.ai_provider_title,
            SetupPage::PortalPermissions => setup_wizard_text.portal_permissions_title,
            SetupPage::Microphone => setup_wizard_text.microphone_title,
            SetupPage::ScreenRecording | SetupPage::ScreenRecordingGranted => setup_wizard_text.screen_recording_title,
            SetupPage::Preferences => setup_wizard_text.preferences_title,
            SetupPage::FirstTry => setup_wizard_text.first_try_title,
        };
        ui.add(Label::new(RichText::new(title).font(Typeface::bold(TITLE_SIZE)).color(TEXT)).wrap());
        ui.add_space(TITLE_GAP - ui.spacing().item_spacing.y);
        match self.page {
            SetupPage::AiProvider => self.ai_provider_page(ui, text),
            SetupPage::PortalPermissions => self.portal_permissions_page(ui, text, setup_wizard_text),
            SetupPage::Microphone => self.microphone_page(ui, text),
            SetupPage::ScreenRecording => self.screen_recording_page(ui, text, setup_wizard_text),
            SetupPage::ScreenRecordingGranted => self.screen_recording_granted_page(ui),
            SetupPage::Preferences => self.preferences_page(ui, text),
            SetupPage::FirstTry => self.first_try_page(ui, text, setup_wizard_text),
        }
    }
}

impl eframe::App for SetupApp {
    /// Transparent, so that the window's corners are rounded.
    fn clear_color(&self, _visuals: &Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // The language of the configuration, else the system's: the wizard
        // offers no other.
        let language = self.form.configuration_file.language();
        let text = SettingsText::of(language);
        let setup_wizard_text = SetupWizardText::of(language);
        // The window has no title bar: it draws its own rounded frame, which
        // the header, the page and the footer lie on without lines between
        // them.
        window_frame(ui);
        Panel::top("setup_header")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(HEADER_HEIGHT)
            .frame(Frame::new().inner_margin(HEADER_MARGIN))
            .show(ui, |ui| self.header(ui, setup_wizard_text));
        let can_go_on = self.can_go_on(ui.ctx());
        let shown_page = self.page;
        Panel::bottom("setup_footer")
            .resizable(false)
            .show_separator_line(false)
            .exact_size(FOOTER_HEIGHT)
            .frame(Frame::new().inner_margin(Margin::symmetric(FOOTER_HORIZONTAL_MARGIN, 0)))
            .show(ui, |ui| self.footer(ui, text, setup_wizard_text, can_go_on));
        // The microphone's test runs only while its page shows it: checked
        // after the footer, which may have just left the page.
        if self.page != SetupPage::Microphone
            && let Some(permissions_state) = &mut self.permissions
        {
            permissions_state.stop_microphone_test();
        }
        CentralPanel::default()
            .frame(Frame::new().inner_margin(PAGE_MARGIN))
            .show(ui, |ui| self.page_contents(ui, text, setup_wizard_text));
        // Closing leaves the setup unfinished: the wizard opens again at the
        // next start.
        close_control(ui, text.close);
        // The header and the footer, drawn before, still show the page left.
        if self.page != shown_page {
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use cyrano_configuration::{ConfigurationFile, KeyedAiProvider, LanguagePreference};
    use eframe::egui::{RawInput, Rect, UiBuilder, pos2};

    use super::*;
    use crate::setup::run_setup_wizard::SETUP_WINDOW_SIZE;
    use crate::setup::setup_frame::{FOOTER_HEIGHT, HEADER_HEIGHT, PAGE_MARGIN};
    use crate::sidebar_logo::sidebar_logo;
    use crate::{BoundTriggers, PortalPermissions, ProviderKeyCheck, ScreenSharing};

    /// Never called: the preferences check no key.
    struct UncalledProviderKeyCheck;

    impl ProviderKeyCheck for UncalledProviderKeyCheck {
        fn check(&self, _keyed_ai_provider: KeyedAiProvider, _provider_key: &str) -> ProviderKeyVerdict {
            unreachable!("the preferences check no key")
        }
    }

    /// Never called: the preferences bring up no dialog.
    struct UncalledPortalPermissions;

    impl PortalPermissions for UncalledPortalPermissions {
        fn bind_shortcut(&self) -> Option<BoundTriggers> {
            unreachable!("the preferences bring up no dialog")
        }

        fn share_screen(&self) -> ScreenSharing {
            unreachable!("the preferences bring up no dialog")
        }
    }

    /// The wizard on the preferences, in the language of
    /// `language_preference`, with the configuration's default shortcut,
    /// and `under_wayland`, with the desktop portal's permissions, before
    /// its dialogs are answered. Its form is built here, as loading one
    /// reads the keychain.
    fn setup_app_on_the_preferences(
        context: &Context,
        home: &Path,
        language_preference: LanguagePreference,
        under_wayland: bool,
    ) -> SetupApp {
        context.set_theme(Theme::Dark);
        Typeface::install(context);
        context.set_style_of(Theme::Dark, settings_style());
        let configuration_file =
            ConfigurationFile { language: Some(language_preference), ..ConfigurationFile::default() };
        let form = SettingsForm::of_file(configuration_file, None, None, None, None);
        let portal_permissions =
            under_wayland.then(|| PortalPermissionsState::new(Arc::new(UncalledPortalPermissions)));
        SetupApp {
            home: home.to_path_buf(),
            configuration_path: ConfigurationDirectory::of_home(home).configuration_file(),
            saved_form: form.clone(),
            form,
            provider_key_checker: ProviderKeyChecker::new(Arc::new(UncalledProviderKeyCheck)),
            permissions: None,
            portal_permissions,
            page: SetupPage::Preferences,
            failed_save: None,
            logo: sidebar_logo(context),
            configuration_ready: Box::new(|| {}),
            outcome: Arc::new(Mutex::new(SetupWizardOutcome::Closed)),
        }
    }

    /// How far below the page's area, between the header and the footer
    /// within the page's margins, the current page's title and contents
    /// reach in the wizard's window: negative when they end above it. A
    /// first frame installs the fonts.
    fn overflow_below_the_page_area(context: &Context, setup_app: &mut SetupApp) -> f32 {
        let window_rect = Rect::from_min_size(pos2(0.0, 0.0), SETUP_WINDOW_SIZE);
        let page_area = Rect::from_min_max(
            pos2(window_rect.left(), window_rect.top() + HEADER_HEIGHT),
            pos2(window_rect.right(), window_rect.bottom() - FOOTER_HEIGHT),
        ) - PAGE_MARGIN;
        let language = setup_app.form.configuration_file.language();
        let mut contents_bottom = 0.0;
        for time in [0.0, 0.1] {
            let raw_input = RawInput { screen_rect: Some(window_rect), time: Some(time), ..RawInput::default() };
            context
                .run_ui(raw_input, |ui| {
                    let page_response = ui.scope_builder(UiBuilder::new().max_rect(page_area), |ui| {
                        setup_app.page_contents(ui, SettingsText::of(language), SetupWizardText::of(language));
                    });
                    contents_bottom = page_response.response.rect.bottom();
                })
                .drop_without_applying_deltas();
        }
        contents_bottom - page_area.bottom()
    }

    #[test]
    fn the_preferences_page_fits_in_the_window_in_every_language() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();

        // Exercise
        let overflows = LanguagePreference::ALL.map(|language_preference| {
            let context = Context::default();
            let mut setup_app = setup_app_on_the_preferences(&context, home.path(), language_preference, false);
            (language_preference, overflow_below_the_page_area(&context, &mut setup_app))
        });

        // Verify
        let overflowing_languages: Vec<_> = overflows.into_iter().filter(|(_, overflow)| *overflow > 0.0).collect();
        assert!(overflowing_languages.is_empty(), "points below the page's area: {overflowing_languages:?}");
    }

    #[test]
    fn the_preferences_page_under_wayland_fits_in_the_window_in_every_language() {
        // Setup SUT
        let home = tempfile::tempdir().unwrap();

        // Exercise
        let overflows = LanguagePreference::ALL.map(|language_preference| {
            let context = Context::default();
            let mut setup_app = setup_app_on_the_preferences(&context, home.path(), language_preference, true);
            (language_preference, overflow_below_the_page_area(&context, &mut setup_app))
        });

        // Verify
        let overflowing_languages: Vec<_> = overflows.into_iter().filter(|(_, overflow)| *overflow > 0.0).collect();
        assert!(overflowing_languages.is_empty(), "points below the page's area: {overflowing_languages:?}");
    }
}
