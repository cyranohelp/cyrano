use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{KeyObserver, RequirementError};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xinput::{self, ConnectionExt as _, EventMask, XIEventMask};
use x11rb::rust_connection::RustConnection;

/// Sees the user's key presses on X11: XInput 2's raw presses, which reach
/// every client that asks for them, in any window, from version 2.1 on, even
/// while another client grabs them. A thread of its own reads them, until the
/// press after the observer is dropped; it keeps only when the last one
/// came.
pub struct X11rbKeyObserver {
    last_key_press_at: Arc<Mutex<Option<Instant>>>,
}

impl X11rbKeyObserver {
    pub fn connect() -> Result<X11rbKeyObserver, RequirementError> {
        let (connection, screen_number) = RustConnection::connect(None).map_err(describe)?;
        let root = connection.setup().roots[screen_number].root;
        connection.xinput_xi_query_version(2, 2).map_err(describe)?.reply().map_err(describe)?;
        connection
            .xinput_xi_select_events(
                root,
                &[EventMask {
                    deviceid: u16::from(xinput::Device::ALL_MASTER),
                    mask: vec![XIEventMask::RAW_KEY_PRESS],
                }],
            )
            .map_err(describe)?
            .check()
            .map_err(describe)?;
        let last_key_press_at = Arc::new(Mutex::new(None));
        let observed_last_key_press_at = Arc::clone(&last_key_press_at);
        thread::Builder::new()
            .name("x11rb-key-observer".to_string())
            .spawn(move || {
                // The connection fails only when the X server goes, and the
                // desktop session with it. A new configuration makes a new
                // observer: the thread of the dropped one ends at the next
                // press, with its connection.
                while let Ok(event) = connection.wait_for_event() {
                    if Arc::strong_count(&observed_last_key_press_at) == 1 {
                        return;
                    }
                    if is_raw_key_press(&event) {
                        *observed_last_key_press_at.lock().unwrap_or_else(PoisonError::into_inner) =
                            Some(Instant::now());
                    }
                }
            })
            .map_err(describe)?;
        Ok(X11rbKeyObserver { last_key_press_at })
    }
}

impl KeyObserver for X11rbKeyObserver {
    fn since_last_key_press(&self) -> Result<Option<Duration>, RequirementError> {
        Ok(self.last_key_press_at.lock().unwrap_or_else(PoisonError::into_inner).map(|instant| instant.elapsed()))
    }
}

#[expect(clippy::wildcard_enum_match_arm, reason = "x11rb's events, of which only raw key presses matter here")]
fn is_raw_key_press(event: &Event) -> bool {
    match event {
        Event::XinputRawKeyPress(_) => true,
        _other_event => false,
    }
}

fn describe(error: impl std::fmt::Display) -> RequirementError {
    RequirementError::new(format!("the key observer: {error}"))
}
