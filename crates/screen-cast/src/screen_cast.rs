use std::collections::HashMap;
use std::ops::ControlFlow;
use std::os::fd::OwnedFd;
use std::thread;
use std::time::{Duration, Instant};

use zbus::{Connection, ObjectPath, OwnedObjectPath, OwnedVariant, Variant};

use crate::portal_request::{CALL_TIMEOUT, DESKTOP_PORTAL, PortalOptions, bounded_call, handle_token, portal_request};
use crate::read_cast_stream::read_cast_stream;
use crate::{CastFrame, CursorMode, PrimaryDisplayGeometry, ScreenCastFailure};

/// Nobody answers the portal's dialog before it has appeared: GNOME Shell
/// takes `SHOW_WINDOW_ANIMATION_TIME`, 150 ms, to show a new window, and a
/// person more to see it and click. A start that restores a choice answers
/// in 6 to 40 ms. So a start that took this long may have asked the user,
/// and one that took less did not.
const LEAST_DIALOG_ANSWER_TIME: Duration = Duration::from_millis(150);
/// How long a cast whose start may have asked waits before its frames:
/// GNOME Shell animates a closing window away for
/// `DESTROY_WINDOW_ANIMATION_TIME`, 150 ms, from when the user answered,
/// before the portal says so; a frame painted meanwhile would show the
/// dialog shrinking. The rest lets it paint the screen without the dialog.
const DIALOG_CLOSING_TIME: Duration = Duration::from_millis(250);

/// The source types of `SelectSources`: monitors only, so that the dialog
/// offers no window.
const MONITOR_SOURCE_TYPE: u32 = 1;
/// The persist mode that keeps the user's choice until the desktop app
/// revokes it, across its restarts and the desktop session's, behind a
/// restore token: the dialog shows once.
const PERSISTENT_PERSIST_MODE: u32 = 2;

/// One screen cast of the screen cast portal: a session of the portal,
/// started on the monitor that the user chose in its dialog or that a restore
/// token restored, whose stream PipeWire carries. While it is open, GNOME
/// shows its screen sharing indicator in the top bar, and for at least five
/// seconds. It ends when dropped.
pub struct ScreenCast {
    connection: Connection,
    session: OwnedObjectPath,
    /// The PipeWire node of the stream of the monitor.
    node_id: u32,
    /// The monitor's top-left corner in the compositor's logical layout.
    position: (i32, i32),
    /// The token that restores the choice, which replaces the one given, or
    /// none if the user did not ask the portal to remember it.
    pub(crate) restore_token: Option<String>,
    /// Whether the portal may have shown its dialog: the screen may still
    /// show it closing.
    may_have_asked: bool,
}

impl ScreenCast {
    /// Starts a screen cast of one monitor, with the pointer as
    /// `cursor_mode` says, restoring the choice of `restore_token` if the
    /// portal still has it, and otherwise asking the user in its dialog, for
    /// at most `start_timeout`. The portal tells
    /// neither whether it restored the choice nor whether it asked: a token
    /// that it refuses, or one whose monitor it no longer finds, brings the
    /// dialog and may come back unchanged, so the time the start took tells.
    pub(crate) fn start(
        connection: &Connection,
        restore_token: Option<&str>,
        cursor_mode: CursorMode,
        start_timeout: Duration,
    ) -> Result<ScreenCast, ScreenCastFailure> {
        let session_results = portal_request(
            connection,
            "CreateSession",
            |handle_token| {
                let options: PortalOptions = HashMap::from([
                    ("handle_token", Variant::from(handle_token)),
                    ("session_handle_token", session_token()),
                ]);
                (options,)
            },
            CALL_TIMEOUT,
        )?;
        let session = session_results
            .get("session_handle")
            .and_then(|session_handle| String::try_from(session_handle.clone()).ok())
            .and_then(|session_handle| OwnedObjectPath::try_from(session_handle).ok())
            .ok_or("the screen cast portal made no session")?;
        let mut screen_cast = ScreenCast {
            connection: connection.clone(),
            session,
            node_id: 0,
            position: (0, 0),
            restore_token: None,
            may_have_asked: restore_token.is_none(),
        };
        // The session closes when the screen cast is dropped, whatever fails.
        screen_cast.select_sources(restore_token, cursor_mode)?;
        let started_at = Instant::now();
        screen_cast.start_stream(start_timeout)?;
        screen_cast.may_have_asked |= started_at.elapsed() >= LEAST_DIALOG_ANSWER_TIME;
        Ok(screen_cast)
    }

    fn select_sources(&self, restore_token: Option<&str>, cursor_mode: CursorMode) -> Result<(), ScreenCastFailure> {
        portal_request(
            &self.connection,
            "SelectSources",
            |handle_token| {
                let mut options: PortalOptions = HashMap::from([
                    ("handle_token", Variant::from(handle_token)),
                    ("types", Variant::from(MONITOR_SOURCE_TYPE)),
                    ("multiple", Variant::from(false)),
                    ("cursor_mode", Variant::from(cursor_mode.portal_value())),
                    ("persist_mode", Variant::from(PERSISTENT_PERSIST_MODE)),
                ]);
                if let Some(restore_token) = restore_token {
                    options.insert("restore_token", Variant::from(restore_token));
                }
                (self.session_path(), options)
            },
            CALL_TIMEOUT,
        )
        .map(|_| ())
    }

    fn start_stream(&mut self, start_timeout: Duration) -> Result<(), ScreenCastFailure> {
        let start_results = portal_request(
            &self.connection,
            "Start",
            |handle_token| {
                let options: PortalOptions = HashMap::from([("handle_token", Variant::from(handle_token))]);
                // No parent window: the desktop app's windows are X11 ones,
                // hidden while it looks.
                (self.session_path(), "", options)
            },
            start_timeout,
        )?;
        let streams: Vec<(u32, HashMap<String, OwnedVariant>)> = start_results
            .get("streams")
            .and_then(|streams| streams.try_clone().ok())
            .and_then(|streams| streams.try_into().ok())
            .ok_or("the screen cast portal started no stream")?;
        let [(node_id, stream_properties)] = streams.as_slice() else {
            return Err(format!("the screen cast portal started {} streams, not one", streams.len()).into());
        };
        self.node_id = *node_id;
        self.position = stream_properties
            .get("position")
            .and_then(|position| <(i32, i32)>::try_from(position.try_clone().ok()?).ok())
            .ok_or("the screen cast portal did not say where the shared monitor is")?;
        self.restore_token = start_results
            .get("restore_token")
            .and_then(|restore_token| String::try_from(restore_token.try_clone().ok()?).ok());
        Ok(())
    }

    /// Whether the monitor of the cast is the primary display: logical
    /// monitors never overlap, but where they mirror each other, which shows
    /// the same.
    pub(crate) fn shows(&self, primary_display_geometry: &PrimaryDisplayGeometry) -> bool {
        self.position == (primary_display_geometry.logical_x, primary_display_geometry.logical_y)
    }

    /// The monitor's top-left corner in the compositor's logical layout.
    pub(crate) fn position(&self) -> (i32, i32) {
        self.position
    }

    /// Reads the stream from a new connection to PipeWire, as a stream named
    /// `stream_name`, until `on_iteration` breaks: it is given each new
    /// frame, and none every few milliseconds meanwhile. GNOME paints the
    /// first frame as the stream starts, after the dialog has closed if the
    /// start may have asked, and a new one whenever the screen changes.
    pub fn read_frames(
        &self,
        stream_name: &str,
        on_iteration: impl FnMut(Option<CastFrame<'_>>) -> ControlFlow<()>,
    ) -> Result<(), String> {
        if self.may_have_asked {
            thread::sleep(DIALOG_CLOSING_TIME);
        }
        read_cast_stream(self.open_pipewire_remote()?, self.node_id, stream_name, on_iteration)
    }

    /// A connection to PipeWire that reaches the cast's stream only.
    fn open_pipewire_remote(&self) -> Result<OwnedFd, String> {
        let options: PortalOptions = HashMap::new();
        let pipewire_remote: zbus::OwnedFd = bounded_call(
            &self.connection,
            (DESKTOP_PORTAL.0, DESKTOP_PORTAL.1, "org.freedesktop.portal.ScreenCast"),
            "OpenPipeWireRemote",
            &(self.session_path(), options),
            CALL_TIMEOUT,
        )?
        .body()
        .deserialize()
        .map_err(|error| format!("the screen cast portal's OpenPipeWireRemote: {error}"))?;
        Ok(pipewire_remote.into())
    }

    fn session_path(&self) -> ObjectPath<'_> {
        self.session.as_ref()
    }
}

impl Drop for ScreenCast {
    /// Ends the cast, and with it GNOME's indicator, after its least time.
    fn drop(&mut self) {
        // The portal closes a session itself after a failed start, and the
        // session bus may be gone: nothing is left to close then.
        let _ = bounded_call(
            &self.connection,
            (DESKTOP_PORTAL.0, self.session.as_str(), "org.freedesktop.portal.Session"),
            "Close",
            &(),
            CALL_TIMEOUT,
        );
    }
}

/// The token that names a new session of the portal.
fn session_token() -> Variant<'static> {
    Variant::from(handle_token())
}
