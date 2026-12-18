use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use futures_lite::StreamExt;
use zbus::Proxy;

use crate::eframe_host::gnome_display::{DISPLAY_CONFIG, GnomeDisplay, display_config_connection};

/// GNOME's displays, read again on a thread of its own whenever Mutter's
/// display configuration changes, as when the user changes a display's scale
/// or the primary display in GNOME's Settings.
pub(crate) struct WatchedGnomeDisplays {
    latest: Arc<Mutex<Result<Vec<GnomeDisplay>, String>>>,
}

impl WatchedGnomeDisplays {
    /// Reads GNOME's displays, and calls `wake` after each change. Fails
    /// where Mutter's display configuration does not answer, as on another
    /// desktop than GNOME.
    pub(crate) fn watch(wake: impl Fn() + Send + 'static) -> Result<WatchedGnomeDisplays, String> {
        let describe = |error: zbus::Error| format!("GNOME's display configuration: {error}");
        let connection = display_config_connection().map_err(describe)?;
        let (bus_name, object_path, interface) = DISPLAY_CONFIG;
        // Before the first read, so that no change falls between the two.
        let mut monitors_changes = zbus::block_on(async {
            let proxy = Proxy::new(&connection, bus_name, object_path, interface).await?;
            proxy.receive_signal("MonitorsChanged").await
        })
        .map_err(describe)?;
        let latest = Arc::new(Mutex::new(Ok(GnomeDisplay::read_all(&connection)?)));
        let thread_latest = Arc::clone(&latest);
        thread::spawn(move || {
            // Each change is waited for in a `zbus::block_on` of its own: the
            // read that follows makes its own, which may not run inside
            // another.
            while zbus::block_on(monitors_changes.next()).is_some() {
                *thread_latest.lock().unwrap_or_else(PoisonError::into_inner) = GnomeDisplay::read_all(&connection);
                wake();
            }
        });
        Ok(WatchedGnomeDisplays { latest })
    }

    /// The display of `connector`, as GNOME showed it last.
    pub(crate) fn display_of(&self, connector: &str) -> Result<GnomeDisplay, String> {
        let latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        let gnome_displays = latest.as_ref().map_err(Clone::clone)?;
        gnome_displays
            .iter()
            .find(|gnome_display| gnome_display.connector == connector)
            .cloned()
            .ok_or_else(|| format!("GNOME's displays: GNOME shows no display on {connector}"))
    }
}
