use std::path::PathBuf;
use std::time::Duration;

use zbus::Connection;

use crate::restore_token_file::RestoreTokenFile;
use crate::{CursorMode, PrimaryDisplayGeometry, ScreenCast, ScreenCastFailure};

/// How long the user may take to answer the "Share Screen" dialog. People
/// who are not at ease with the computer may read it slowly, or ask someone:
/// past this, the dialog closes and the cast fails.
const DIALOG_TIMEOUT: Duration = Duration::from_secs(300);

/// Casts the primary display through the desktop portal's screen cast
/// portal, for the screen capturer and for remote support sessions alike.
///
/// The first cast asks the user in the portal's "Share Screen" dialog, with
/// "Remember this selection" ticked: the portal then gives a restore token,
/// kept in a file, with which later casts, of this process or of the next
/// one, show no dialog. A token is worth something only to the desktop app's
/// app ID, under which the entrypoint registers its connection. A cast shows
/// the dialog again whenever the portal refuses the token or finds its
/// monitor no more. A user who unticks "Remember this selection" gets no
/// token, and is asked at every cast.
///
/// Known limit: the portal forgets a token as it restores it, so two casts
/// that start at the same moment, as a screenshot's and a remote support
/// session's, may bring the dialog back for the second.
pub struct ScreenCastPortal {
    connection: Connection,
    restore_token_file: RestoreTokenFile,
    primary_display_geometry: PrimaryDisplayGeometryReader,
}

/// Reads where the primary display is now.
type PrimaryDisplayGeometryReader = Box<dyn Fn() -> Result<PrimaryDisplayGeometry, String> + Send + Sync>;

impl ScreenCastPortal {
    /// Casts through `connection`, to the session bus, which the entrypoint
    /// registered with the desktop portal under the desktop app's app ID;
    /// keeps the restore token in `restore_token_path`; and checks each cast
    /// against the primary display that `primary_display_geometry` reads.
    pub fn new(
        connection: Connection,
        restore_token_path: PathBuf,
        primary_display_geometry: impl Fn() -> Result<PrimaryDisplayGeometry, String> + Send + Sync + 'static,
    ) -> Self {
        ScreenCastPortal {
            connection,
            restore_token_file: RestoreTokenFile { path: restore_token_path },
            primary_display_geometry: Box::new(primary_display_geometry),
        }
    }

    /// Starts a cast of the primary display, with the pointer as
    /// `cursor_mode` says, and gives it with the primary display's geometry.
    /// It may wait for the user's answer in the dialog.
    ///
    /// The portal's dialog offers every display: a user who shares another
    /// than the primary one, as on a laptop beside an external display, or
    /// whose token restores a display that is no longer primary, is refused
    /// here, and the token forgotten, so that the next cast asks again.
    pub fn cast_primary_display(
        &self,
        cursor_mode: CursorMode,
    ) -> Result<(ScreenCast, PrimaryDisplayGeometry), ScreenCastFailure> {
        let primary_display_geometry = (self.primary_display_geometry)()?;
        let restore_token = self.restore_token_file.load();
        let screen_cast = ScreenCast::start(&self.connection, restore_token.as_deref(), cursor_mode, DIALOG_TIMEOUT)?;
        if !screen_cast.shows(&primary_display_geometry) {
            self.restore_token_file.save(None);
            eprintln!(
                "cyrano: the screen cast portal shared the display at {:?}, not the primary display",
                screen_cast.position()
            );
            return Err(ScreenCastFailure::OtherDisplayShared);
        }
        self.restore_token_file.save(screen_cast.restore_token.as_deref());
        Ok((screen_cast, primary_display_geometry))
    }
}
