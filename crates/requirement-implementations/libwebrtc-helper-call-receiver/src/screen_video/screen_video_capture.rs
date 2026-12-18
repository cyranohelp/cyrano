use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use libwebrtc::desktop_capturer::{
    CaptureError, CaptureSource, DesktopCaptureSourceType, DesktopCapturer, DesktopCapturerOptions,
};
use libwebrtc::prelude::{VideoFrame, VideoRotation};
use libwebrtc::video_source::native::NativeVideoSource;

use crate::ScreenVideoSource;
use crate::screen_video::screen_video_frame::screen_video_frame;

/// The time between two captures of the screen: thirty a second, as a
/// browser shares a screen. libwebrtc's encoder drops frames, and lowers the
/// resolution, as the bandwidth and the processor require.
pub(crate) const CAPTURE_INTERVAL: Duration = Duration::from_millis(33);

/// The width and height of the frame that the video last showed, in pixels,
/// which the helper's pointer is converted to.
pub(crate) type ScreenshotSize = Arc<Mutex<Option<(u32, u32)>>>;

/// Captures the primary display from its [`ScreenVideoSource`], on a thread
/// of its own, and feeds it to the screen's video track, until dropped.
/// Unlike the AI support session's screenshots, the video shows the desktop
/// app's windows and the pointer: the helper sees the screen exactly as the
/// user does, their own marks included.
pub(crate) struct ScreenVideoCapture {
    stop_sender: Sender<()>,
    capture_thread: Option<JoinHandle<()>>,
}

impl ScreenVideoCapture {
    pub(crate) fn start(
        screen_video_source: ScreenVideoSource,
        video_source: NativeVideoSource,
        screenshot_size: ScreenshotSize,
    ) -> Self {
        let (stop_sender, stop_receiver) = mpsc::channel::<()>();
        let capture_thread = thread::spawn(move || match screen_video_source {
            ScreenVideoSource::LibwebrtcCapturer => {
                capture_with_libwebrtc(video_source, screenshot_size, stop_receiver)
            }
            #[cfg(target_os = "linux")]
            ScreenVideoSource::ScreenCastPortal(screen_cast_portal) => {
                crate::screen_video::cast_screen_video::cast_screen_video(
                    &screen_cast_portal,
                    video_source,
                    screenshot_size,
                    stop_receiver,
                )
            }
        });
        ScreenVideoCapture { stop_sender, capture_thread: Some(capture_thread) }
    }
}

/// Captures with libwebrtc's own desktop capturer, which stays on the thread
/// that made it, as libwebrtc's capturers expect, until `stop_receiver`
/// receives.
fn capture_with_libwebrtc(
    video_source: NativeVideoSource,
    screenshot_size: ScreenshotSize,
    stop_receiver: Receiver<()>,
) {
    let mut options = DesktopCapturerOptions::new(DesktopCaptureSourceType::Screen);
    options.set_include_cursor(true);
    // The system's picker would ask the user which screen to share.
    #[cfg(target_os = "macos")]
    options.set_sck_system_picker(false);
    let Some(mut desktop_capturer) = DesktopCapturer::new(options) else {
        eprintln!("cyrano: remote support session: the screen cannot be captured");
        return;
    };
    let primary_display = primary_display_source(&desktop_capturer);
    let mut last_capture_failed = false;
    desktop_capturer.start_capture(primary_display, move |capture_result| match capture_result {
        Ok(desktop_frame) => {
            let (width, height) = (desktop_frame.width() as u32, desktop_frame.height() as u32);
            *screenshot_size.lock().unwrap_or_else(PoisonError::into_inner) = Some((width, height));
            video_source.capture_frame(&VideoFrame {
                rotation: VideoRotation::VideoRotation0,
                // Zero stamps the frame with the time it is given.
                timestamp_us: 0,
                frame_metadata: None,
                buffer: screen_video_frame(desktop_frame.data(), desktop_frame.stride(), width, height),
            });
            last_capture_failed = false;
        }
        // A temporary failure, such as a screen that has not changed
        // yet, passes with the next capture.
        Err(CaptureError::Temporary) => {}
        Err(CaptureError::Permanent) => {
            // Once per failure, not thirty times a second.
            if !last_capture_failed {
                eprintln!("cyrano: remote support session: the screen capture failed");
            }
            last_capture_failed = true;
        }
    });
    loop {
        let capture_started = Instant::now();
        desktop_capturer.capture_frame();
        match stop_receiver.recv_timeout(CAPTURE_INTERVAL.saturating_sub(capture_started.elapsed())) {
            Err(RecvTimeoutError::Timeout) => {}
            Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

impl Drop for ScreenVideoCapture {
    fn drop(&mut self) {
        // The thread may have ended already, if it could not capture or it
        // panicked.
        let _ = self.stop_sender.send(());
        if let Some(capture_thread) = self.capture_thread.take() {
            let _ = capture_thread.join();
        }
    }
}

/// The primary display among the capturer's screens, whose pixels the
/// helper's pointer is in: on macOS, the main display; elsewhere, the first
/// screen listed. None leaves the capturer's own choice.
fn primary_display_source(desktop_capturer: &DesktopCapturer) -> Option<CaptureSource> {
    let screens = desktop_capturer.get_source_list();
    #[cfg(target_os = "macos")]
    {
        let main_display_id = u64::from(objc2_core_graphics::CGMainDisplayID());
        if let Some(main_display) = screens.iter().find(|screen| screen.id() == main_display_id) {
            return Some(main_display.clone());
        }
    }
    screens.into_iter().next()
}
