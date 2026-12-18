//! What the screen shows, as GNOME Shell captures it.

use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use image::RgbaImage;

use crate::GnomeShell;

/// Numbers the screenshots of a test process, which name their files.
static SCREENSHOT_NUMBER: AtomicU32 = AtomicU32::new(0);

impl GnomeShell {
    /// The whole stage, without the pointer, in the pixels of its monitors:
    /// with the first monitor alone, in its own pixels at every scale. Through
    /// `org.gnome.Shell.Screenshot`, which GNOME Shell refuses to an ordinary
    /// application, but not in unsafe mode.
    pub fn screenshot(&self) -> RgbaImage {
        let number = SCREENSHOT_NUMBER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("cyrano-gnome-shell-test-{}-{number}.png", process::id()));
        let (success, used_path): (bool, String) = zbus::block_on(self.connection().call_method(
            Some("org.gnome.Shell.Screenshot"),
            "/org/gnome/Shell/Screenshot",
            Some("org.gnome.Shell.Screenshot"),
            "Screenshot",
            &(false, false, path.to_string_lossy().as_ref()),
        ))
        .unwrap()
        .body()
        .deserialize()
        .unwrap();
        assert!(success, "GNOME Shell took no screenshot");
        // GNOME Shell encodes the image through glycin's loader, a process of
        // its own: the file may not be whole yet.
        let deadline = Instant::now() + Duration::from_secs(5);
        let screenshot = loop {
            match image::open(&used_path) {
                Ok(screenshot) => break screenshot.to_rgba8(),
                Err(error) => assert!(Instant::now() < deadline, "GNOME Shell's screenshot is unreadable: {error}"),
            }
            thread::sleep(Duration::from_millis(50));
        };
        std::fs::remove_file(&used_path).unwrap();
        screenshot
    }
}
