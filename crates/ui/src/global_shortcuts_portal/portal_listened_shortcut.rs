use std::time::{Duration, Instant};

use cyrano_ai_support_session::Command;
use global_hotkey::HotKeyState;
use zbus::OwnedObjectPath;

use crate::listened_shortcut::shortcut_command;
use crate::{BoundTriggers, ShortcutMode};

/// The portal's ID of the shortcut, which GNOME keeps its triggers under, for
/// the desktop app's app ID.
pub(crate) const SHORTCUT_ID: &str = "shortcut";

/// GNOME's default key repeat, which activates a held shortcut again after
/// the delay, then at every interval: a slower key repeat makes its repeats
/// count as new presses, and none makes a held shortcut count as let go
/// 750 ms after its press.
const KEY_REPEAT_DELAY: Duration = Duration::from_millis(500);
const KEY_REPEAT_INTERVAL: Duration = Duration::from_millis(30);
/// How much later than its cadence a repeat may come, by the time that GNOME
/// gives it, which is the repeat timer's own.
const REPEAT_LATENESS: Duration = Duration::from_millis(50);
/// How long after its cadence a repeat that has not reached the desktop app,
/// through the session bus and the desktop portal, shows that the key was
/// let go.
const REPEAT_ARRIVAL_LATENESS: Duration = Duration::from_millis(250);

/// What the global shortcuts portal's signals are read against: the session
/// that bound the shortcut, the trigger it bound it to, how the shortcut
/// works, and whether it is held down.
#[derive(Debug, PartialEq)]
pub(crate) struct PortalListenedShortcut {
    /// `None` while no session has bound the shortcut, as while the desktop's
    /// dialog asks the user.
    pub(crate) session: Option<OwnedObjectPath>,
    pub(crate) bound_triggers: BoundTriggers,
    pub(crate) shortcut_mode: ShortcutMode,
    /// The shortcut while it is held: activated and neither deactivated nor
    /// let go since.
    pub(crate) held: Option<HeldShortcut>,
}

/// A shortcut activated and not let go since: when GNOME last activated it,
/// by its own time in milliseconds and by when the activation arrived, and
/// whether GNOME repeated it since the press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HeldShortcut {
    pub(crate) activated_at: u64,
    pub(crate) arrived_at: Instant,
    pub(crate) repeated: bool,
}

impl HeldShortcut {
    /// How long after its last activation GNOME repeats it while its key is
    /// held.
    fn cadence(&self) -> Duration {
        if self.repeated { KEY_REPEAT_INTERVAL } else { KEY_REPEAT_DELAY }
    }

    /// When it counts as let go, unless GNOME activates it again before.
    fn release_deadline(&self) -> Instant {
        self.arrived_at + self.cadence() + REPEAT_ARRIVAL_LATENESS
    }
}

impl PortalListenedShortcut {
    /// The command of the activation, or the deactivation, of the shortcut
    /// of `shortcut_id` by `session`, which GNOME gives at `timestamp`, in
    /// milliseconds, and which arrives at `arrived_at`, while the desktop app
    /// is `listening` or not.
    ///
    /// An activation of a held shortcut at the cadence of GNOME's key repeat
    /// repeats its press, and gives none; any other is a new press. GNOME
    /// reports no release of a key whose modifier was let go first, as Ctrl
    /// of Ctrl+F12, so a shortcut may stay held here though its key is up:
    /// its next press, later than a repeat would come, still counts.
    pub(crate) fn command(
        &mut self,
        session: &OwnedObjectPath,
        shortcut_id: &str,
        hot_key_state: HotKeyState,
        (timestamp, arrived_at): (u64, Instant),
        listening: bool,
    ) -> Option<Command> {
        // A signal sent before a change may name a session closed since.
        if self.session.as_ref() != Some(session) {
            return None;
        }
        if shortcut_id != SHORTCUT_ID {
            return None;
        }
        let held = &mut self.held;
        match (hot_key_state, *held) {
            (HotKeyState::Pressed, Some(held_shortcut))
                if Duration::from_millis(timestamp.saturating_sub(held_shortcut.activated_at))
                    <= held_shortcut.cadence() + REPEAT_LATENESS =>
            {
                *held = Some(HeldShortcut { activated_at: timestamp, arrived_at, repeated: true });
                return None;
            }
            (HotKeyState::Pressed, _) => {
                *held = Some(HeldShortcut { activated_at: timestamp, arrived_at, repeated: false });
            }
            // Its release counted already, when its repeats stopped.
            (HotKeyState::Released, None) => return None,
            (HotKeyState::Released, Some(_)) => *held = None,
        }
        shortcut_command(self.shortcut_mode, hot_key_state, listening)
    }

    /// When the held shortcut is let go, if GNOME does not activate it again
    /// before. `None` while it is not held.
    pub(crate) fn release_deadline(&self) -> Option<Instant> {
        self.held.map(|held_shortcut| held_shortcut.release_deadline())
    }

    /// The command of the held shortcut if its repeats stopped by `now`
    /// without a deactivation, which GNOME does not report when a modifier
    /// is let go first: it is let go, as its release would, while the
    /// desktop app is `listening` or not.
    pub(crate) fn release_lapsed(&mut self, now: Instant, listening: bool) -> Vec<Command> {
        if !self.held.is_some_and(|held_shortcut| now >= held_shortcut.release_deadline()) {
            return Vec::new();
        }
        self.held = None;
        shortcut_command(self.shortcut_mode, HotKeyState::Released, listening).into_iter().collect()
    }

    /// Takes `session` and the trigger it bound, in place of the last ones,
    /// with the shortcut not held: `None` when none bound it.
    pub(crate) fn bind(&mut self, session: Option<OwnedObjectPath>, bound_triggers: BoundTriggers) {
        self.session = session;
        self.bound_triggers = bound_triggers;
        self.held = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_push_to_talk_mode_the_first_activation_starts_an_ai_support_session() {
        // Setup SUT
        let session = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/1_2/a").unwrap();
        let mut portal_listened_shortcut = PortalListenedShortcut {
            session: Some(session.clone()),
            bound_triggers: BoundTriggers::default(),
            shortcut_mode: ShortcutMode::PushToTalk,
            held: None,
        };

        // Exercise
        let command = portal_listened_shortcut.command(
            &session,
            SHORTCUT_ID,
            HotKeyState::Pressed,
            (1_000, Instant::now()),
            false,
        );

        // Verify
        assert_eq!(command, Some(Command::StartAiSupportSession));
    }

    #[test]
    fn an_activation_at_the_delay_of_the_key_repeat_repeats_the_press_and_gives_no_command() {
        // Setup SUT
        let session = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/1_2/a").unwrap();
        let pressed_at = Instant::now();
        let mut portal_listened_shortcut = PortalListenedShortcut {
            session: Some(session.clone()),
            bound_triggers: BoundTriggers::default(),
            shortcut_mode: ShortcutMode::PushToTalk,
            held: Some(HeldShortcut { activated_at: 1_000, arrived_at: pressed_at, repeated: false }),
        };

        // Exercise
        let command = portal_listened_shortcut.command(
            &session,
            SHORTCUT_ID,
            HotKeyState::Pressed,
            (1_500, pressed_at + Duration::from_millis(500)),
            true,
        );

        // Verify
        assert_eq!(command, None);
    }

    #[test]
    fn a_press_long_after_one_whose_release_gnome_did_not_report_starts_an_ai_support_session_again() {
        // Setup SUT
        let session = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/1_2/a").unwrap();
        let pressed_at = Instant::now();
        let mut portal_listened_shortcut = PortalListenedShortcut {
            session: Some(session.clone()),
            bound_triggers: BoundTriggers::default(),
            shortcut_mode: ShortcutMode::PushToTalk,
            held: Some(HeldShortcut { activated_at: 1_000, arrived_at: pressed_at, repeated: false }),
        };

        // Exercise
        let command = portal_listened_shortcut.command(
            &session,
            SHORTCUT_ID,
            HotKeyState::Pressed,
            (6_000, pressed_at + Duration::from_secs(5)),
            false,
        );

        // Verify
        assert_eq!(command, Some(Command::StartAiSupportSession));
    }

    #[test]
    fn in_push_to_talk_mode_repeats_that_stop_without_a_deactivation_end_the_speech_once_overdue() {
        // Setup SUT
        let session = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/1_2/a").unwrap();
        let pressed_at = Instant::now();
        let mut portal_listened_shortcut = PortalListenedShortcut {
            session: Some(session.clone()),
            bound_triggers: BoundTriggers::default(),
            shortcut_mode: ShortcutMode::PushToTalk,
            held: Some(HeldShortcut { activated_at: 1_530, arrived_at: pressed_at, repeated: true }),
        };

        // Exercise
        let commands = portal_listened_shortcut.release_lapsed(pressed_at + Duration::from_secs(1), true);

        // Verify
        assert_eq!(commands, vec![Command::FinishSpeaking]);
    }

    #[test]
    fn a_deactivation_after_the_repeats_stopped_gives_no_second_end_of_the_speech() {
        // Setup SUT
        let session = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/1_2/a").unwrap();
        let pressed_at = Instant::now();
        let mut portal_listened_shortcut = PortalListenedShortcut {
            session: Some(session.clone()),
            bound_triggers: BoundTriggers::default(),
            shortcut_mode: ShortcutMode::PushToTalk,
            held: Some(HeldShortcut { activated_at: 1_000, arrived_at: pressed_at, repeated: false }),
        };
        portal_listened_shortcut.release_lapsed(pressed_at + Duration::from_secs(1), true);

        // Exercise
        let command = portal_listened_shortcut.command(
            &session,
            SHORTCUT_ID,
            HotKeyState::Released,
            (2_100, pressed_at + Duration::from_millis(1_100)),
            false,
        );

        // Verify
        assert_eq!(command, None);
    }

    #[test]
    fn an_activation_by_a_session_closed_since_gives_no_command() {
        // Setup SUT
        let session = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/1_2/a").unwrap();
        let mut portal_listened_shortcut = PortalListenedShortcut {
            session: Some(session.clone()),
            bound_triggers: BoundTriggers::default(),
            shortcut_mode: ShortcutMode::PushToTalk,
            held: None,
        };
        let closed_session = OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/1_2/b").unwrap();

        // Exercise
        let command = portal_listened_shortcut.command(
            &closed_session,
            SHORTCUT_ID,
            HotKeyState::Pressed,
            (1_000, Instant::now()),
            false,
        );

        // Verify
        assert_eq!(command, None);
    }
}
