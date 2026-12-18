//! Tests against GNOME Shell on Wayland, with PipeWire and GNOME's desktop
//! portal, and Cyrano's `.desktop` file and command where the `.deb` installs
//! them, so that the portal registers the app ID. `scripts/gnome-shell-tests.sh`
//! runs them, one at a time, in a headless GNOME Shell in unsafe mode, which
//! lets them answer the portal's "Share Screen" dialog from a virtual
//! keyboard, and take GNOME Shell's own screenshots to compare, with two of
//! Mutter's virtual monitors side by side and a native Wayland window, and
//! with GNOME Shell's animations on, as on a real desktop. Each keeps its
//! restore token in a directory of its own: the portal keeps every choice
//! that it restores, but none is restored without its token.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{RequirementError, ScreenCapturer, Screenshot};
use cyrano_desktop_portal::register_app_id;
use cyrano_gnome_shell_testing::{FIRST_MONITOR_HEIGHT, FIRST_MONITOR_WIDTH, GnomeShell, LayoutMode, PortalDialog};
use cyrano_screen_cast::{PrimaryDisplayGeometry, ScreenCastPortal};
use cyrano_screen_cast_portal_screen_capturer::ScreenCastPortalScreenCapturer;
use image::RgbaImage;
use zbus::Connection;

/// The title of the screen cast portal's dialog, and the mnemonic of its
/// Share button.
const SHARE_SCREEN_DIALOG_TITLE: &str = "Share Screen";
const SHARE_MNEMONIC: char = 's';
/// How long the portal may take to show its dialog, starting on demand.
const DIALOG_TIMEOUT: Duration = Duration::from_secs(20);
/// How long a capture may take, rendering in software, when no dialog shows.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(20);
/// The rows at the top of the display that the comparisons leave out: GNOME
/// Shell's top bar, whose clock changes and where the screen sharing
/// indicator shows while a cast is open, in logical pixels.
const TOP_BAR_HEIGHT: f64 = 40.0;

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_one_a_screenshot_is_the_primary_display_in_its_own_pixels() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let token_directory = tempfile::tempdir().unwrap();

    // Exercise
    let (_, screenshot) = capture_sharing_in_the_dialog(&gnome_shell, screen_capturer(token_directory.path()));

    // Verify
    let screenshot = screenshot.unwrap();
    assert_eq!(
        (screenshot.width, screenshot.height, screenshot.scale_factor),
        (FIRST_MONITOR_WIDTH as u32, FIRST_MONITOR_HEIGHT as u32, 1.0)
    );
    assert_like_gnome_shells_screenshot(&gnome_shell, &screenshot);
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_one_and_a_half_a_screenshot_is_the_primary_display_in_its_own_pixels() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.5);
    let token_directory = tempfile::tempdir().unwrap();

    // Exercise
    let (_, screenshot) = capture_sharing_in_the_dialog(&gnome_shell, screen_capturer(token_directory.path()));

    // Verify
    let screenshot = screenshot.unwrap();
    assert_eq!(
        (screenshot.width, screenshot.height, screenshot.scale_factor),
        (FIRST_MONITOR_WIDTH as u32, FIRST_MONITOR_HEIGHT as u32, 1.5)
    );
    assert_like_gnome_shells_screenshot(&gnome_shell, &screenshot);
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_second_capture_needs_no_dialog() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let token_directory = tempfile::tempdir().unwrap();
    let (screen_capturer, first_screenshot) =
        capture_sharing_in_the_dialog(&gnome_shell, screen_capturer(token_directory.path()));
    first_screenshot.unwrap();

    // Exercise
    let (_, screenshot) = capture_without_a_dialog(&gnome_shell, screen_capturer);

    // Verify
    assert!(screenshot.is_ok(), "{screenshot:?}");
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_capture_on_a_new_connection_registered_anew_needs_no_dialog() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let token_directory = tempfile::tempdir().unwrap();
    capture_sharing_in_the_dialog(&gnome_shell, screen_capturer(token_directory.path())).1.unwrap();

    // Exercise
    // As a restarted desktop app's, in this process.
    let (_, screenshot) = capture_without_a_dialog(&gnome_shell, screen_capturer(token_directory.path()));

    // Verify
    assert!(screenshot.is_ok(), "{screenshot:?}");
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_cancelled_dialog_fails_the_capture_as_not_shared_and_keeps_no_restore_token() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let token_directory = tempfile::tempdir().unwrap();

    // Exercise
    let capture = capture_in_background(screen_capturer(token_directory.path()));
    PortalDialog::shown(&gnome_shell, SHARE_SCREEN_DIALOG_TITLE, DIALOG_TIMEOUT).unwrap().cancel();
    let (_, screenshot) = capture.join().unwrap();

    // Verify
    assert_eq!(screenshot.err(), Some(RequirementError::ScreenNotShared));
    assert!(!restore_token_path(token_directory.path()).exists());
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_capture_shows_a_change_of_the_screen_made_just_before() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let token_directory = tempfile::tempdir().unwrap();
    let (screen_capturer, first_screenshot) =
        capture_sharing_in_the_dialog(&gnome_shell, screen_capturer(token_directory.path()));
    first_screenshot.unwrap();

    // Exercise
    let _rectangle = StageRectangle::show(&gnome_shell, (600, 500), (300, 200), "#ff00ff");
    let (_, screenshot) = capture_without_a_dialog(&gnome_shell, screen_capturer);

    // Verify
    // The middle of the rectangle.
    assert_eq!(pixel(&screenshot.unwrap(), 750, 600), [0xFF, 0x00, 0xFF, 0xFF]);
}

/// A screen capturer of the primary display as GNOME Shell shows it, on a
/// new connection registered under the desktop app's app ID, as the
/// entrypoint's, keeping its restore token in `token_directory`.
fn screen_capturer(token_directory: &Path) -> ScreenCastPortalScreenCapturer {
    let connection = zbus::block_on(Connection::session()).unwrap();
    register_app_id(&connection).unwrap();
    ScreenCastPortalScreenCapturer::new(Arc::new(ScreenCastPortal::new(
        connection,
        restore_token_path(token_directory),
        || Ok(primary_display_geometry(&GnomeShell::connect())),
    )))
}

/// Where GNOME Shell's primary display is in its logical layout, and its size
/// in its own pixels.
fn primary_display_geometry(gnome_shell: &GnomeShell) -> PrimaryDisplayGeometry {
    let words = gnome_shell.eval(
        "const display = global.display; const primary = display.get_primary_monitor();
         const geometry = display.get_monitor_geometry(primary); const scale = display.get_monitor_scale(primary);
         [geometry.x, geometry.y, geometry.width * scale, geometry.height * scale, scale].join(' ')",
    );
    let numbers: Vec<f64> = words.trim_matches('"').split(' ').map(|number| number.parse().unwrap()).collect();
    PrimaryDisplayGeometry {
        logical_x: numbers[0] as i32,
        logical_y: numbers[1] as i32,
        pixel_width: numbers[2].round() as u32,
        pixel_height: numbers[3].round() as u32,
        scale: numbers[4],
    }
}

type Capture = JoinHandle<(ScreenCastPortalScreenCapturer, Result<Screenshot, RequirementError>)>;

/// Captures on a thread of its own, which may wait for the dialog, and gives
/// the screen capturer back with the screenshot.
fn capture_in_background(screen_capturer: ScreenCastPortalScreenCapturer) -> Capture {
    thread::spawn(move || {
        let screenshot = screen_capturer.capture();
        (screen_capturer, screenshot)
    })
}

/// Captures, sharing the primary display, the only one, in the dialog.
fn capture_sharing_in_the_dialog(
    gnome_shell: &GnomeShell,
    screen_capturer: ScreenCastPortalScreenCapturer,
) -> (ScreenCastPortalScreenCapturer, Result<Screenshot, RequirementError>) {
    let capture = capture_in_background(screen_capturer);
    PortalDialog::shown(gnome_shell, SHARE_SCREEN_DIALOG_TITLE, DIALOG_TIMEOUT)
        .expect("the portal showed no dialog")
        .press_button(SHARE_MNEMONIC);
    capture.join().unwrap()
}

/// Captures on a thread of its own, and fails if the portal shows its dialog
/// meanwhile, which it then closes, so that the next test finds none.
fn capture_without_a_dialog(
    gnome_shell: &GnomeShell,
    screen_capturer: ScreenCastPortalScreenCapturer,
) -> (ScreenCastPortalScreenCapturer, Result<Screenshot, RequirementError>) {
    let capture = capture_in_background(screen_capturer);
    let deadline = Instant::now() + CAPTURE_TIMEOUT;
    while !capture.is_finished() {
        if let Some(share_screen_dialog) = PortalDialog::shown(gnome_shell, SHARE_SCREEN_DIALOG_TITLE, Duration::ZERO) {
            share_screen_dialog.cancel();
            panic!("the portal showed its dialog");
        }
        assert!(Instant::now() < deadline, "the capture took longer than {CAPTURE_TIMEOUT:?}");
        thread::sleep(Duration::from_millis(50));
    }
    capture.join().unwrap()
}

/// Checks that `screenshot` shows what GNOME Shell's own screenshot of its
/// primary display shows, below the top bar: pixel for pixel, but for a few
/// that rendering may round otherwise.
fn assert_like_gnome_shells_screenshot(gnome_shell: &GnomeShell, screenshot: &Screenshot) {
    let gnome_shells_screenshot: RgbaImage = gnome_shell.screenshot();
    let primary_display_on_stage = gnome_shell.primary_display_on_stage();
    let origin = primary_display_on_stage.screenshot_point(gnome_shell, gnome_shells_screenshot.width(), 0.0, 0.0);
    let top_rows = (TOP_BAR_HEIGHT * screenshot.scale_factor).round() as u32;
    let mut differing_pixels = 0;
    for y in top_rows..screenshot.height {
        for x in 0..screenshot.width {
            let offset = ((y * screenshot.width + x) * 4) as usize;
            let pixel = &screenshot.rgba[offset..offset + 3];
            let gnome_shells_pixel = gnome_shells_screenshot.get_pixel(origin.0 + x, origin.1 + y);
            if pixel.iter().zip(gnome_shells_pixel.0).any(|(own, gnome_shells)| own.abs_diff(gnome_shells) > 8) {
                differing_pixels += 1;
            }
        }
    }
    let compared_pixels = (screenshot.height - top_rows) * screenshot.width;
    assert!(
        differing_pixels * 1000 < compared_pixels,
        "{differing_pixels} of {compared_pixels} pixels differ from GNOME Shell's screenshot"
    );
}

/// The RGBA pixel of `screenshot` at `(x, y)`.
fn pixel(screenshot: &Screenshot, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * screenshot.width + x) * 4) as usize;
    screenshot.rgba[offset..offset + 4].try_into().unwrap()
}

/// A rectangle of one colour that GNOME Shell draws above everything on its
/// stage, until it is dropped: a change of the screen that a test makes, and
/// finds again in a screenshot.
struct StageRectangle<'a> {
    gnome_shell: &'a GnomeShell,
}

impl<'a> StageRectangle<'a> {
    /// Shows the rectangle at `(x, y)` of the stage, `width` by `height`
    /// units of it, in `css_colour`, such as `#ff00ff`, from GNOME Shell's
    /// next frame.
    fn show(gnome_shell: &'a GnomeShell, (x, y): (i32, i32), (width, height): (i32, i32), css_colour: &str) -> Self {
        gnome_shell.eval(&format!(
            "const St = imports.gi.St;
             globalThis.cyranoTestRectangle?.destroy();
             globalThis.cyranoTestRectangle = new St.Widget({{
                 x: {x}, y: {y}, width: {width}, height: {height}, style: 'background-color: {css_colour}' }});
             global.stage.add_child(globalThis.cyranoTestRectangle);"
        ));
        StageRectangle { gnome_shell }
    }
}

impl Drop for StageRectangle<'_> {
    /// Removes the rectangle, without failing again on a failed test's
    /// unwinding.
    fn drop(&mut self) {
        let _ = self
            .gnome_shell
            .try_eval("globalThis.cyranoTestRectangle?.destroy(); delete globalThis.cyranoTestRectangle;");
    }
}

/// The file of the restore token in `token_directory`.
fn restore_token_path(token_directory: &Path) -> PathBuf {
    token_directory.join("screen-cast-restore-token")
}
