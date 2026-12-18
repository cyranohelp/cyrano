use eframe::egui::Rect;
use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSPanel, NSPopUpMenuWindowLevel, NSScreen, NSView, NSWindow,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, NSString};

/// The primary display's frame, in AppKit's global coordinates, whose origin
/// is its bottom-left corner. The overlay covers it.
pub(crate) fn primary_display_frame(main_thread_marker: MainThreadMarker) -> NSRect {
    NSScreen::screens(main_thread_marker).firstObject().map_or(NSRect::ZERO, |screen| screen.frame())
}

/// `rect`, in the overlay's points from the primary display's top-left
/// corner, in AppKit's global coordinates.
pub(crate) fn appkit_frame(rect: Rect, primary_display_frame: NSRect) -> NSRect {
    let height = f64::from(rect.height());
    NSRect::new(
        NSPoint::new(f64::from(rect.min.x), primary_display_frame.size.height - f64::from(rect.min.y) - height),
        NSSize::new(f64::from(rect.width()), height),
    )
}

/// The overlay: transparent, letting clicks through, above every application,
/// its open menus included, and on every Space, full-screen ones included.
/// Above the menus, since a step may point at a menu's item, which the
/// target's ring and the mascot must not hide under. While it catches clicks,
/// during the first look, a click on it leaves the user's application active.
pub(crate) fn overlay_window(
    main_thread_marker: MainThreadMarker,
    frame: NSRect,
    view: &NSView,
    title: &str,
) -> Retained<NSWindow> {
    let window = non_activating_panel(main_thread_marker, frame, view, title);
    window.setIgnoresMouseEvents(true);
    window.setLevel(NSPopUpMenuWindowLevel + 1);
    window
}

/// The panel: like the overlay, above it.
pub(crate) fn panel_window(main_thread_marker: MainThreadMarker, view: &NSView, title: &str) -> Retained<NSWindow> {
    let window =
        non_activating_panel(main_thread_marker, NSRect::new(NSPoint::ZERO, NSSize::new(1.0, 1.0)), view, title);
    window.setLevel(NSPopUpMenuWindowLevel + 2);
    window
}

/// A borderless panel that never makes the desktop app the active application
/// nor takes the keyboard, so that a click on it leaves the user's
/// application as it was. A plain window would activate the desktop app.
fn non_activating_panel(
    main_thread_marker: MainThreadMarker,
    frame: NSRect,
    view: &NSView,
    title: &str,
) -> Retained<NSWindow> {
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(main_thread_marker),
        frame,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    panel.setBecomesKeyOnlyIfNeeded(true);
    // A panel otherwise hides whenever its application is not active, which
    // the desktop app never is.
    panel.setHidesOnDeactivate(false);
    let window = Retained::into_super(panel);
    set_up_desktop_app_window(&window, view, title);
    window
}

fn set_up_desktop_app_window(window: &NSWindow, view: &NSView, title: &str) {
    // SAFETY: the window is kept by its owner, not released when it closes.
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(&NSString::from_str(title));
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    window.setContentView(Some(view));
}
