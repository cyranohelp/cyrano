use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use cyrano_configuration::{ConfigurationDirectory, Language, Shortcut};
use cyrano_theme::{RAISED, Typeface};
use eframe::egui::{
    CentralPanel, Context, Frame, Id, Margin, Panel, Rect, Stroke, TextureHandle, Theme, Ui, ViewportCommand, Visuals,
};

use crate::account::account_state::AccountState;
use crate::helpers::helpers_state::HelpersState;
use crate::helpers::user_profile_state::UserProfileState;
use crate::memory_state::MemoryState;
use crate::pages::pinned_title_page::{SCROLL_BAR_GUTTER, pinned_title_page};
use crate::permission::permissions_state::PermissionsState;
use crate::provider_key::provider_key_checker::ProviderKeyChecker;
use crate::provider_options::voice_sample_state::VoiceSampleState;
use crate::save_outcome::SaveOutcome;
use crate::settings_form::SettingsForm;
use crate::settings_page::SettingsPage;
use crate::settings_style::settings_style;
use crate::settings_theme::{PAGE_MARGIN, PAGE_VERTICAL_MARGIN, SIDEBAR_WIDTH};
use crate::sidebar_logo::sidebar_logo;
use crate::text::SettingsText;
use crate::window_chrome::close_control::close_control;
use crate::window_chrome::close_control_look::CloseControlLook;
use crate::window_chrome::window_drag_area::window_drag_area;
use crate::window_chrome::window_frame::{WINDOW_BORDER_WIDTH, window_frame};
use crate::{BoundTriggers, SettingsWindowCapabilities, SettingsWindowOutcome};

/// Above the sidebar's header, which starts below the traffic lights when
/// they take the window's top left corner.
const SIDEBAR_TOP_MARGIN: i8 = match CloseControlLook::OF_SYSTEM {
    CloseControlLook::Macos => 48,
    CloseControlLook::Xfce | CloseControlLook::Windows => 28,
};

/// The settings window's state. Its pages are drawn by the `pages` modules.
pub(crate) struct SettingsApp {
    pub(crate) home: PathBuf,
    pub(crate) configuration_path: PathBuf,
    pub(crate) form: SettingsForm,
    /// The form as last loaded or saved: the form has changes when it differs.
    pub(crate) saved_form: SettingsForm,
    pub(crate) account: AccountState,
    pub(crate) provider_key_checker: ProviderKeyChecker,
    pub(crate) voice_sample: VoiceSampleState,
    pub(crate) helpers: HelpersState,
    pub(crate) user_profile: UserProfileState,
    /// What the memory holds, as the saved configuration keeps it.
    pub(crate) memory: MemoryState,
    /// `None` on a system with no permissions to grant.
    pub(crate) permissions: Option<PermissionsState>,
    /// Whether `config.toml` could not be read, in which case the form starts
    /// from the default configuration, until a save replaces the file.
    pub(crate) configuration_load_failed: bool,
    pub(crate) save_outcome: Option<SaveOutcome>,
    pub(crate) selected_page: SettingsPage,
    /// The shortcut of the desktop app, if it does not work: not
    /// registered, or, under Wayland, not bound by the desktop.
    pub(crate) unregistered_shortcut: Option<Shortcut>,
    /// The trigger that the desktop bound the shortcut to, under Wayland.
    pub(crate) bound_triggers: BoundTriggers,
    /// Whether the window had the focus at the last frame, to read the
    /// memory again when it regains it.
    pub(crate) window_focused: bool,
    /// The language of the window's title, set when it changes.
    pub(crate) title_language: Option<Language>,
    /// The logo beside the window's name, decoded once.
    pub(crate) sidebar_logo: TextureHandle,
    /// How the window ended, which `run_settings_window` returns.
    pub(crate) outcome: Arc<Mutex<SettingsWindowOutcome>>,
}

impl SettingsApp {
    /// Loads the files under `home`, starts asking about the account, and
    /// gives `context` the window's look. The window opens on `settings_page`,
    /// says that the `unregistered_shortcut` does not work, shows the
    /// `bound_triggers` in place of the configured shortcut, and writes
    /// how it ended to `outcome`.
    pub(crate) fn new(
        context: &Context,
        home: PathBuf,
        settings_window_capabilities: SettingsWindowCapabilities,
        settings_page: SettingsPage,
        unregistered_shortcut: Option<Shortcut>,
        bound_triggers: BoundTriggers,
        outcome: Arc<Mutex<SettingsWindowOutcome>>,
    ) -> Self {
        // The window is dark like the desktop app, whatever the system's theme.
        context.set_theme(Theme::Dark);
        Typeface::install(context);
        context.set_style_of(Theme::Dark, settings_style());
        let configuration_path = ConfigurationDirectory::of_home(&home).configuration_file();
        let permissions = settings_window_capabilities.permissions;
        let (form, configuration_load_failed) =
            SettingsForm::load(&home, Some(settings_window_capabilities.start_at_login));
        let memory = MemoryState::read(
            &home,
            form.configuration_file.memory_days.unwrap_or_default(),
            form.configuration_file.memory_keeps_conversations.unwrap_or(false),
        );
        SettingsApp {
            home,
            configuration_path,
            saved_form: form.clone(),
            form,
            account: AccountState::new(context, settings_window_capabilities.cloud_account),
            provider_key_checker: ProviderKeyChecker::new(settings_window_capabilities.provider_key_check),
            voice_sample: VoiceSampleState::new(settings_window_capabilities.voice_sample_reader),
            user_profile: UserProfileState::new(Arc::clone(&settings_window_capabilities.helper_list)),
            helpers: HelpersState::new(settings_window_capabilities.helper_list),
            memory,
            // Without permissions to grant, the page is left out, and the
            // window opens on the first page instead.
            selected_page: if settings_page == SettingsPage::Permissions && permissions.is_none() {
                SettingsPage::default()
            } else {
                settings_page
            },
            unregistered_shortcut,
            bound_triggers,
            permissions: permissions.map(PermissionsState::new),
            configuration_load_failed,
            save_outcome: None,
            window_focused: true,
            title_language: None,
            sidebar_logo: sidebar_logo(context),
            outcome,
        }
    }

    /// Saves the changes, as the restarted desktop app reads only the files, and
    /// ends the window, asking the desktop app to restart. A failed save keeps the
    /// window open, its save bar saying why.
    pub(crate) fn restart(&mut self, context: &Context) {
        if self.form != self.saved_form || self.configuration_load_failed {
            self.save();
            if !matches!(self.save_outcome, Some(SaveOutcome::Saved)) {
                return;
            }
        }
        *self.outcome.lock().unwrap_or_else(PoisonError::into_inner) = SettingsWindowOutcome::RestartRequested;
        context.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Reads the memory again while its page shows, as an AI support session
    /// may have added to it since.
    pub(crate) fn read_memory_again(&mut self) {
        if self.selected_page == SettingsPage::Memory {
            self.memory = MemoryState::read(
                &self.home,
                self.saved_form.configuration_file.memory_days.unwrap_or_default(),
                self.saved_form.configuration_file.memory_keeps_conversations.unwrap_or(false),
            );
        }
    }

    pub(crate) fn save(&mut self) {
        let save_outcome = self.form.save(&self.configuration_path, &self.home);
        if let SaveOutcome::Saved = save_outcome {
            self.saved_form = self.form.clone();
            // The file now holds the form.
            self.configuration_load_failed = false;
            // The memory period may have changed what the memory keeps.
            self.memory = MemoryState::forget_expired_and_read(
                &self.home,
                self.form.configuration_file.memory_days.unwrap_or_default(),
                self.form.configuration_file.memory_keeps_conversations.unwrap_or(false),
            );
        }
        self.save_outcome = Some(save_outcome);
    }
}

impl eframe::App for SettingsApp {
    /// Transparent, so that the window's corners are rounded.
    fn clear_color(&self, _visuals: &Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // The window speaks the language being chosen, from the moment it is.
        let language = self.form.configuration_file.language();
        let text = SettingsText::of(language);
        if self.title_language != Some(language) {
            ui.ctx().send_viewport_cmd(ViewportCommand::Title(text.window_title.to_string()));
            self.title_language = Some(language);
        }
        let window_focused = ui.ctx().input(|input| input.viewport().focused.unwrap_or(true));
        if window_focused && !self.window_focused {
            self.read_memory_again();
        }
        self.window_focused = window_focused;
        // The window has no title bar: it draws its own rounded frame, and
        // the sidebar and the page's top margin move it.
        window_frame(ui);
        let window_rect = ui.ctx().content_rect();
        let sidebar_rect = Panel::left("sidebar")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin { left: 16, right: 16, top: SIDEBAR_TOP_MARGIN, bottom: 24 }))
            .show(ui, |ui| {
                window_drag_area(ui, ui.clip_rect(), Id::unique("sidebar_drag"));
                self.sidebar(ui, text);
            })
            .response
            .rect;
        ui.painter().vline(sidebar_rect.right(), sidebar_rect.y_range(), Stroke::new(1.0, RAISED));
        // The microphone's test runs only while its page shows it: checked
        // after the sidebar, which may have just left the page, as no frame
        // may follow to stop it.
        if self.selected_page != SettingsPage::Permissions
            && let Some(permissions_state) = &mut self.permissions
        {
            permissions_state.stop_microphone_test();
        }
        // The remote support and permissions pages act at once, as each
        // change is made: they have nothing to save, and no save bar. No
        // line separates the bar from the page.
        if self.selected_page.has_save_bar() {
            Panel::bottom("save_bar")
                .resizable(false)
                .show_separator_line(false)
                .exact_size(84.0)
                .frame(Frame::new().inner_margin(Margin::symmetric(PAGE_MARGIN, 0)))
                .show(ui, |ui| self.save_bar(ui, text));
        }
        let top_margin_rect = Rect::from_x_y_ranges(
            sidebar_rect.right()..=window_rect.right(),
            window_rect.top()..=window_rect.top() + f32::from(PAGE_VERTICAL_MARGIN),
        );
        window_drag_area(ui, top_margin_rect, Id::unique("page_top_drag"));
        // The page scrolls down to the save bar, or else to the window's
        // border, which its bottom fade would cover.
        let page_frame = Frame::new().inner_margin(Margin {
            left: PAGE_MARGIN,
            right: PAGE_MARGIN - SCROLL_BAR_GUTTER,
            top: PAGE_VERTICAL_MARGIN,
            bottom: if self.selected_page.has_save_bar() { 0 } else { WINDOW_BORDER_WIDTH },
        });
        CentralPanel::default().frame(page_frame).show(ui, |ui| {
            let title = self.selected_page.title(text);
            pinned_title_page(ui, title, |ui| self.page(ui, text, language));
        });
        // Over the sidebar or the page, in the window's corner.
        close_control(ui, text.close);
    }
}
