//! Captures the primary display with ScreenCaptureKit, which leaves the
//! desktop app's own windows out, so the desktop app stays on the screen while it
//! captures. It needs macOS 14 and the Screen Recording permission. On other
//! systems this crate has nothing to offer and is never selected.

use cyrano_ai_support_session::{RequirementError, ScreenCapturer, Screenshot};

/// Captures the primary display on macOS, without the desktop app's windows.
#[derive(Default)]
pub struct ScreenCaptureKitScreenCapturer;

impl ScreenCaptureKitScreenCapturer {
    pub fn new() -> Self {
        ScreenCaptureKitScreenCapturer
    }
}

impl ScreenCapturer for ScreenCaptureKitScreenCapturer {
    fn capture(&self) -> Result<Screenshot, RequirementError> {
        platform::capture()
    }

    fn shows_desktop_app(&self) -> bool {
        false
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::c_void;
    use std::sync::mpsc::{self, SyncSender};
    use std::time::Duration;

    use block2::RcBlock;
    use cyrano_ai_support_session::{RequirementError, Screenshot};
    use objc2::AnyThread;
    use objc2::rc::Retained;
    use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize, Type};
    use objc2_core_graphics::{
        CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo, CGImageByteOrderInfo,
        CGMainDisplayID, kCGColorSpaceSRGB,
    };
    use objc2_foundation::{NSArray, NSError};
    use objc2_screen_capture_kit::{
        SCContentFilter, SCScreenshotManager, SCShareableContent, SCStreamConfiguration, SCWindow,
    };

    /// ScreenCaptureKit has been reported to take seconds to list the
    /// screen's content, and at times never to answer: past this, the capture
    /// fails instead of stalling the AI support session.
    const CAPTURE_TIMEOUT: Duration = Duration::from_secs(10);

    /// What the completion handlers hand back to the capturing thread.
    type Capture = Result<CapturedImage, String>;

    struct CapturedImage {
        image: CFRetained<CGImage>,
        /// The display's width in points.
        width_in_points: f64,
    }

    pub(super) fn capture() -> Result<Screenshot, RequirementError> {
        let (sender, receiver) = mpsc::sync_channel::<Capture>(1);
        let on_shareable_content = RcBlock::new(move |content: *mut SCShareableContent, error: *mut NSError| {
            // SAFETY: ScreenCaptureKit passes valid objects, or null.
            let content = unsafe { content.as_ref() };
            let started = match content {
                Some(content) => capture_primary_display(content, sender.clone()),
                None => Err(describe(error)),
            };
            if let Err(message) = started {
                // The capturing thread may have stopped waiting.
                let _ = sender.try_send(Err(message));
            }
        });
        // SAFETY: the block lives as long as ScreenCaptureKit needs it, which
        // retains it.
        unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&on_shareable_content) };
        let captured_image = receiver
            .recv_timeout(CAPTURE_TIMEOUT)
            .map_err(|_| RequirementError::new("ScreenCaptureKit gave no screenshot in time"))?
            .map_err(|message| RequirementError::new(format!("screen capture: {message}")))?;
        screenshot_of(&captured_image)
    }

    /// Starts the capture of the primary display, leaving out every window of
    /// this process. Window by window, and not as an application: the
    /// application would be the whole bundle, whose other processes, the
    /// settings window and the setup wizard, must stay in the screenshot,
    /// since the user may ask about them.
    fn capture_primary_display(content: &SCShareableContent, sender: SyncSender<Capture>) -> Result<(), String> {
        let main_display_id = CGMainDisplayID();
        // SAFETY: plain reads of the shareable content.
        let display = unsafe { content.displays() }
            .iter()
            .find(|display| unsafe { display.displayID() } == main_display_id)
            .ok_or("ScreenCaptureKit lists no primary display")?;
        let desktop_app_process_id = std::process::id() as i32;
        // SAFETY: plain reads of the shareable content.
        let desktop_app_windows: Vec<Retained<SCWindow>> = unsafe { content.windows() }
            .iter()
            .filter(|window| {
                unsafe { window.owningApplication() }
                    .is_some_and(|application| unsafe { application.processID() } == desktop_app_process_id)
            })
            .collect();
        let desktop_app_windows = NSArray::from_retained_slice(&desktop_app_windows);
        // SAFETY: the display and the windows come from the same shareable
        // content.
        let content_filter = unsafe {
            SCContentFilter::initWithDisplay_excludingWindows(SCContentFilter::alloc(), &display, &desktop_app_windows)
        };
        let width_in_points = unsafe { display.width() } as f64;
        let height_in_points = unsafe { display.height() } as f64;
        let pixels_per_point = f64::from(unsafe { content_filter.pointPixelScale() });
        let configuration = unsafe { SCStreamConfiguration::new() };
        // SAFETY: plain settings of a configuration this function owns.
        unsafe {
            configuration.setWidth((width_in_points * pixels_per_point).round() as usize);
            configuration.setHeight((height_in_points * pixels_per_point).round() as usize);
            configuration.setShowsCursor(false);
        }
        let on_image = RcBlock::new(move |image: *mut CGImage, error: *mut NSError| {
            // SAFETY: ScreenCaptureKit passes a valid image, or null; the
            // image is retained here so that it outlives the handler.
            let captured = match unsafe { image.as_ref() } {
                Some(image) => Ok(CapturedImage { image: image.retain(), width_in_points }),
                None => Err(describe(error)),
            };
            // The capturing thread may have stopped waiting.
            let _ = sender.try_send(captured);
        });
        // SAFETY: the filter and configuration are valid, and ScreenCaptureKit
        // retains the block.
        unsafe {
            SCScreenshotManager::captureImageWithFilter_configuration_completionHandler(
                &content_filter,
                &configuration,
                Some(&on_image),
            );
        }
        Ok(())
    }

    fn screenshot_of(captured_image: &CapturedImage) -> Result<Screenshot, RequirementError> {
        let image = &captured_image.image;
        let width = CGImage::width(Some(image));
        let height = CGImage::height(Some(image));
        let rgba = rgba_pixels(image, width, height)?;
        Ok(Screenshot {
            width: u32::try_from(width).map_err(|_| RequirementError::new("the screenshot is too wide"))?,
            height: u32::try_from(height).map_err(|_| RequirementError::new("the screenshot is too tall"))?,
            rgba: rgba.into(),
            scale_factor: width as f64 / captured_image.width_in_points,
        })
    }

    /// Draws `image` into an RGBA buffer in sRGB, whatever the image's own
    /// pixel format.
    fn rgba_pixels(image: &CGImage, width: usize, height: usize) -> Result<Vec<u8>, RequirementError> {
        let mut rgba = vec![0u8; width * height * 4];
        // SAFETY: a plain read of a static name that CoreGraphics defines.
        let color_space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
        // SAFETY: the buffer holds `height` rows of `width * 4` bytes, and
        // outlives the context, which is dropped before the buffer is read.
        let context = unsafe {
            CGBitmapContextCreate(
                rgba.as_mut_ptr().cast::<c_void>(),
                width,
                height,
                8,
                width * 4,
                color_space.as_deref(),
                CGImageAlphaInfo::PremultipliedLast.0 | CGImageByteOrderInfo::Order32Big.0,
            )
        }
        .ok_or_else(|| RequirementError::new("CoreGraphics could not make a bitmap for the screenshot"))?;
        let bounds = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(width as f64, height as f64));
        CGContext::draw_image(Some(&context), bounds, Some(image));
        drop(context);
        Ok(rgba)
    }

    fn describe(error: *mut NSError) -> String {
        // SAFETY: ScreenCaptureKit passes a valid error, or null.
        match unsafe { error.as_ref() } {
            Some(error) => error.localizedDescription().to_string(),
            None => "ScreenCaptureKit failed without saying why".to_string(),
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use cyrano_ai_support_session::{RequirementError, Screenshot};

    pub(super) fn capture() -> Result<Screenshot, RequirementError> {
        Err(RequirementError::new("ScreenCaptureKit is only on macOS"))
    }
}
