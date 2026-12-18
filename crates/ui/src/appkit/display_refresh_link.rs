use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::NSScreen;
use objc2_foundation::{NSObject, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::CADisplayLink;

use crate::appkit::frame_requests::display_refreshed;

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this class does
    // not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CyranoDisplayRefreshTarget"]
    /// What the display link calls at each refresh.
    struct DisplayRefreshTarget;

    impl DisplayRefreshTarget {
        #[unsafe(method(displayRefreshed:))]
        fn display_refreshed(&self, _display_link: &CADisplayLink) {
            display_refreshed();
        }
    }
);

/// Calls [`display_refreshed`] on the main thread at each refresh of the
/// primary display, where the desktop app's windows are, while it runs. A frame
/// painted then is shown at the next refresh, so that what moves, moves
/// evenly: frames from a timer drift against the display, which then shows
/// some of them twice and skips others.
pub(crate) struct DisplayRefreshLink {
    display_link: Retained<CADisplayLink>,
}

impl DisplayRefreshLink {
    /// A link that does not run yet, or `None` on a Mac without a display.
    pub(crate) fn new(main_thread_marker: MainThreadMarker) -> Option<DisplayRefreshLink> {
        let primary_screen = NSScreen::screens(main_thread_marker).firstObject()?;
        // SAFETY: `init` is NSObject's designated initializer.
        let target: Retained<DisplayRefreshTarget> =
            unsafe { msg_send![DisplayRefreshTarget::alloc(main_thread_marker), init] };
        // SAFETY: the target has the method of the selector, which takes the
        // display link. The link retains its target.
        let display_link = unsafe { primary_screen.displayLinkWithTarget_selector(&target, sel!(displayRefreshed:)) };
        display_link.setPaused(true);
        // SAFETY: this is the main thread, whose run loop it is. The common
        // modes keep the link running while a menu is open.
        unsafe { display_link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        Some(DisplayRefreshLink { display_link })
    }

    /// Starts or stops the calls. A stopped link does not wake the desktop app.
    pub(crate) fn set_running(&self, running: bool) {
        self.display_link.setPaused(!running);
    }
}
