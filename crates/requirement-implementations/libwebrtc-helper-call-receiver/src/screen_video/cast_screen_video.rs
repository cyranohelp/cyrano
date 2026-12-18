use std::ops::ControlFlow;
use std::sync::PoisonError;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

use cyrano_screen_cast::{CursorMode, ScreenCastPortal};
use libwebrtc::prelude::{I420Buffer, VideoFrame, VideoRotation};
use libwebrtc::video_source::native::NativeVideoSource;

use crate::screen_video::load_libwebrtcs_pipewire::load_libwebrtcs_pipewire;
use crate::screen_video::screen_video_capture::{CAPTURE_INTERVAL, ScreenshotSize};
use crate::screen_video::screen_video_frame::screen_video_frame;

/// Casts the primary display through `screen_cast_portal`, with the pointer
/// drawn in, and feeds it to `video_source` until `stop_receiver` receives.
///
/// GNOME sends a frame only when the screen changes, and libwebrtc drops
/// the frames given before the peer connection is up: the newest frame is
/// given again every [`CAPTURE_INTERVAL`], so that the helper sees a screen
/// that does not change.
///
/// Known limit: the first cast may wait for the user's answer in the portal's
/// dialog, and ending the remote support session meanwhile waits for it too.
pub(crate) fn cast_screen_video(
    screen_cast_portal: &ScreenCastPortal,
    video_source: NativeVideoSource,
    screenshot_size: ScreenshotSize,
    stop_receiver: Receiver<()>,
) {
    load_libwebrtcs_pipewire();
    let screen_cast = match screen_cast_portal.cast_primary_display(CursorMode::Embedded) {
        Ok((screen_cast, _)) => screen_cast,
        Err(error) => {
            eprintln!("cyrano: remote support session: the screen cannot be cast: {error}");
            return;
        }
    };
    let mut newest_video_frame: Option<VideoFrame<I420Buffer>> = None;
    let mut last_given_at: Option<Instant> = None;
    let read = screen_cast.read_frames("Cyrano's remote support session", |cast_frame| {
        if let Some(cast_frame) = cast_frame {
            *screenshot_size.lock().unwrap_or_else(PoisonError::into_inner) =
                Some((cast_frame.width, cast_frame.height));
            newest_video_frame = Some(VideoFrame {
                rotation: VideoRotation::VideoRotation0,
                // Zero stamps the frame with the time it is given.
                timestamp_us: 0,
                frame_metadata: None,
                buffer: screen_video_frame(cast_frame.bgrx, cast_frame.stride, cast_frame.width, cast_frame.height),
            });
            last_given_at = None;
        }
        if let Some(video_frame) = &newest_video_frame
            && last_given_at.is_none_or(|given_at| given_at.elapsed() >= CAPTURE_INTERVAL)
        {
            video_source.capture_frame(video_frame);
            last_given_at = Some(Instant::now());
        }
        match stop_receiver.try_recv() {
            Err(TryRecvError::Empty) => ControlFlow::Continue(()),
            Ok(()) | Err(TryRecvError::Disconnected) => ControlFlow::Break(()),
        }
    });
    if let Err(error) = read {
        eprintln!("cyrano: remote support session: the screen cast failed: {error}");
    }
}
