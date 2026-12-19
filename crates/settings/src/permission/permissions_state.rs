use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::Context;

use crate::background_call::BackgroundCall;
use crate::{MicrophonePermission, MicrophoneTest, Permissions};

/// How many of the microphone's recent levels the test shows.
const TEST_LEVEL_COUNT: usize = 20;
/// How often the test takes a level.
const TEST_LEVEL_INTERVAL: Duration = Duration::from_millis(60);
/// A voice's loudness is a small share of full scale: this brings a voice
/// spoken at a desk to the bars' upper half.
const TEST_LEVEL_GAIN: f32 = 6.0;

/// The microphone's test, which shows its levels while a page with the
/// granted microphone shows.
pub(crate) enum MicrophoneTestState {
    Opening(BackgroundCall<Result<Box<dyn MicrophoneTest>, String>>),
    Running { microphone_test: Box<dyn MicrophoneTest>, levels: VecDeque<f32>, last_level_at: Instant },
    Failed,
}

/// What the permissions page knows and does.
pub(crate) struct PermissionsState {
    pub(crate) permissions: Arc<dyn Permissions>,
    /// Read once: the system tells a process only once. `None` where the
    /// system asks no permission to record the screen.
    pub(crate) screen_recording: Option<bool>,
    microphone_request: Option<BackgroundCall<MicrophonePermission>>,
    pub(crate) microphone_test: Option<MicrophoneTestState>,
    /// Whether the user has opened the system's settings for screen
    /// recording, after which restarting is the next thing to do.
    pub(crate) system_settings_opened: bool,
    screen_recording_requested: bool,
}

impl PermissionsState {
    pub(crate) fn new(permissions: Arc<dyn Permissions>) -> PermissionsState {
        PermissionsState {
            screen_recording: permissions.screen_recording(),
            permissions,
            microphone_request: None,
            microphone_test: None,
            system_settings_opened: false,
            screen_recording_requested: false,
        }
    }

    /// Asks the system for the microphone, off the window's thread, as the
    /// call waits for the user to answer the system's dialog.
    pub(crate) fn request_microphone(&mut self, context: &Context) {
        let permissions = Arc::clone(&self.permissions);
        self.microphone_request = Some(BackgroundCall::start(context, move || permissions.request_microphone()));
    }

    /// Whether the system's dialog for the microphone is waiting for the user.
    pub(crate) fn requesting_microphone(&mut self) -> bool {
        if self.microphone_request.as_ref().is_some_and(|request| request.result().is_some()) {
            self.microphone_request = None;
        }
        self.microphone_request.is_some()
    }

    /// Asks the system for screen recording, once, while the page that
    /// grants it shows. Asked when the user opens the system's settings
    /// instead, the system's prompt, which offers to open them too, would
    /// show beside them.
    pub(crate) fn request_screen_recording(&mut self) {
        if self.screen_recording == Some(false) && !self.screen_recording_requested {
            self.permissions.request_screen_recording();
            self.screen_recording_requested = true;
        }
    }

    /// Starts the microphone's test, unless it runs or has failed.
    pub(crate) fn start_microphone_test(&mut self, context: &Context) {
        if self.microphone_test.is_some() {
            return;
        }
        let permissions = Arc::clone(&self.permissions);
        self.microphone_test = Some(MicrophoneTestState::Opening(BackgroundCall::start(context, move || {
            permissions.start_microphone_test()
        })));
    }

    pub(crate) fn stop_microphone_test(&mut self) {
        self.microphone_test = None;
    }

    /// The test's recent levels, oldest first, from 0 to 1, taking a new one
    /// when it is time: `None` while it opens, or once it failed.
    pub(crate) fn microphone_test_levels(&mut self, context: &Context) -> Option<Vec<f32>> {
        if let Some(MicrophoneTestState::Opening(background_call)) = &self.microphone_test
            && let Some(opened) = background_call.result()
        {
            self.microphone_test = Some(match opened {
                Some(Ok(microphone_test)) => MicrophoneTestState::Running {
                    microphone_test,
                    levels: VecDeque::from(vec![0.0; TEST_LEVEL_COUNT]),
                    last_level_at: Instant::now(),
                },
                Some(Err(message)) => {
                    eprintln!("cyrano: the settings: the microphone's test: {message}");
                    MicrophoneTestState::Failed
                }
                None => MicrophoneTestState::Failed,
            });
        }
        let Some(MicrophoneTestState::Running { microphone_test, levels, last_level_at }) = &mut self.microphone_test
        else {
            return None;
        };
        if last_level_at.elapsed() >= TEST_LEVEL_INTERVAL {
            levels.pop_front();
            levels.push_back((microphone_test.level() * TEST_LEVEL_GAIN).min(1.0));
            *last_level_at = Instant::now();
        }
        context.request_repaint_after(TEST_LEVEL_INTERVAL);
        Some(levels.iter().copied().collect())
    }
}
