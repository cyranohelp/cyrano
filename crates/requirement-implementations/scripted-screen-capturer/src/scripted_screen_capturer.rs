use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::{RequirementError, ScreenCapturer, Screenshot};

/// Gives the scripted screenshots in order, repeating the last one. Without
/// any, it fails. Its screenshots show the desktop app unless set otherwise.
/// It may play a capturer for which the system would first ask the user,
/// which then captures nothing without asking.
#[derive(Clone, Default)]
pub struct ScriptedScreenCapturer {
    script: Arc<Mutex<Script>>,
}

struct Script {
    captures: VecDeque<Result<Screenshot, RequirementError>>,
    captures_taken: usize,
    shows_desktop_app: bool,
    would_ask_the_user: bool,
}

impl Default for Script {
    fn default() -> Self {
        Script { captures: VecDeque::new(), captures_taken: 0, shows_desktop_app: true, would_ask_the_user: false }
    }
}

impl ScriptedScreenCapturer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_shows_desktop_app(&self, shows_desktop_app: bool) {
        self.lock_script().shows_desktop_app = shows_desktop_app;
    }

    /// Whether the system would ask the user before a capture, so that
    /// [`ScreenCapturer::capture_without_asking`] captures nothing.
    pub fn set_would_ask_the_user(&self, would_ask_the_user: bool) {
        self.lock_script().would_ask_the_user = would_ask_the_user;
    }

    pub fn push_screenshot(&self, screenshot: Screenshot) {
        self.lock_script().captures.push_back(Ok(screenshot));
    }

    pub fn push_failure(&self, requirement_error: RequirementError) {
        self.lock_script().captures.push_back(Err(requirement_error));
    }

    pub fn captures_taken(&self) -> usize {
        self.lock_script().captures_taken
    }

    fn lock_script(&self) -> std::sync::MutexGuard<'_, Script> {
        self.script.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ScreenCapturer for ScriptedScreenCapturer {
    fn capture(&self) -> Result<Screenshot, RequirementError> {
        let mut script = self.lock_script();
        script.captures_taken += 1;
        if script.captures.len() > 1 {
            return script.captures.pop_front().unwrap_or_else(|| unreachable!("the length was checked"));
        }
        script
            .captures
            .front()
            .cloned()
            .unwrap_or_else(|| Err(RequirementError::new("the scripted screen capturer has no screenshots")))
    }

    fn capture_without_asking(&self) -> Result<Option<Screenshot>, RequirementError> {
        if self.lock_script().would_ask_the_user { Ok(None) } else { self.capture().map(Some) }
    }

    fn shows_desktop_app(&self) -> bool {
        self.lock_script().shows_desktop_app
    }
}
