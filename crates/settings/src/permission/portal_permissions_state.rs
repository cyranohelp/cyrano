use std::sync::Arc;

use eframe::egui::Context;

use crate::background_call::BackgroundCall;
use crate::{BoundTriggers, PortalPermissions, ScreenSharing};

/// What the user answered in the desktop's two dialogs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PortalAnswers {
    /// `None` where the shortcut was not added.
    pub(crate) bound_triggers: Option<BoundTriggers>,
    pub(crate) screen_sharing: ScreenSharing,
}

impl PortalAnswers {
    /// Whether both were granted, the primary display shared.
    pub(crate) fn granted(&self) -> bool {
        self.bound_triggers.is_some() && self.screen_sharing == ScreenSharing::Shared
    }
}

/// What the setup wizard's page of the desktop's dialogs knows and does. It
/// lasts as long as the wizard, so that going back to the page shows what
/// was answered.
pub(crate) struct PortalPermissionsState {
    portal_permissions: Arc<dyn PortalPermissions>,
    /// What the user answered, once the dialogs first came up.
    pub(crate) answers: Option<PortalAnswers>,
    /// The dialogs being shown, which wait for the user.
    asking: Option<BackgroundCall<PortalAnswers>>,
}

impl PortalPermissionsState {
    pub(crate) fn new(portal_permissions: Arc<dyn PortalPermissions>) -> PortalPermissionsState {
        PortalPermissionsState { portal_permissions, answers: None, asking: None }
    }

    /// Whether the dialogs are showing; takes their answers once they are
    /// all answered.
    pub(crate) fn asking(&mut self) -> bool {
        let Some(asking) = &self.asking else {
            return false;
        };
        let Some(answers) = asking.result() else {
            return true;
        };
        self.asking = None;
        // A call that ended without answers, as by a panic, granted nothing.
        self.answers =
            Some(answers.unwrap_or(PortalAnswers { bound_triggers: None, screen_sharing: ScreenSharing::NotShared }));
        false
    }

    /// Brings up both dialogs, in the background, the shortcut's first. On
    /// a retry, the one already granted shows nothing: GNOME binds a
    /// shortcut that it keeps without asking, and the restore token casts
    /// the screen without asking.
    pub(crate) fn ask(&mut self, context: &Context) {
        if self.asking() {
            return;
        }
        let portal_permissions = Arc::clone(&self.portal_permissions);
        self.asking = Some(BackgroundCall::start(context, move || PortalAnswers {
            bound_triggers: portal_permissions.bind_shortcut(),
            screen_sharing: portal_permissions.share_screen(),
        }));
    }

    /// Whether both were granted.
    pub(crate) fn granted(&self) -> bool {
        self.answers.as_ref().is_some_and(PortalAnswers::granted)
    }
}
