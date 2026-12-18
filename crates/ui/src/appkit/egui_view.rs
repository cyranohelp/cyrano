use std::cell::RefCell;
use std::rc::Rc;

use eframe::egui::{Event, Modifiers, PointerButton, Pos2, pos2};
use objc2::rc::Retained;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSEvent, NSResponder, NSTrackingArea, NSTrackingAreaOptions, NSView};
use objc2_foundation::{NSObject, NSPoint, NSRect};

use crate::appkit::frame_requests::request_frame;

/// The mouse input that a view received since its window's last frame.
pub(crate) type PendingEvents = Rc<RefCell<Vec<Event>>>;

pub(crate) struct EguiViewIvars {
    pending_events: PendingEvents,
}

define_class!(
    // SAFETY: NSView has no subclassing requirements, and this class does not
    // implement `Drop`.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CyranoEguiView"]
    #[ivars = EguiViewIvars]
    /// The view that fills a desktop app window. It turns the mouse's events into
    /// egui's, with points measured from the window's top-left corner.
    pub(crate) struct EguiView;

    impl EguiView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        /// The first click on the panel presses its button, even though the
        /// desktop app is not the active application.
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            self.push(Event::PointerMoved(self.position(event)));
        }

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            self.push(Event::PointerMoved(self.position(event)));
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            self.push(Event::PointerGone);
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            self.push_button(event, PointerButton::Primary, true);
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            self.push_button(event, PointerButton::Primary, false);
        }

        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, event: &NSEvent) {
            self.push_button(event, PointerButton::Secondary, true);
        }

        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, event: &NSEvent) {
            self.push_button(event, PointerButton::Secondary, false);
        }

        // Every button beyond the right one counts as the middle one: the
        // desktop app tells apart only the primary button from the others.
        #[unsafe(method(otherMouseDown:))]
        fn other_mouse_down(&self, event: &NSEvent) {
            self.push_button(event, PointerButton::Middle, true);
        }

        #[unsafe(method(otherMouseUp:))]
        fn other_mouse_up(&self, event: &NSEvent) {
            self.push_button(event, PointerButton::Middle, false);
        }
    }
);

impl EguiView {
    pub(crate) fn new(main_thread_marker: MainThreadMarker, frame: NSRect) -> (Retained<EguiView>, PendingEvents) {
        let pending_events = PendingEvents::default();
        let view = Self::alloc(main_thread_marker).set_ivars(EguiViewIvars { pending_events: pending_events.clone() });
        // SAFETY: `initWithFrame:` is NSView's designated initializer.
        let view: Retained<EguiView> = unsafe { msg_send![super(view), initWithFrame: frame] };
        // The panel hovers while the desktop app is not active, so the tracking
        // area works whether or not it is.
        let options = NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::MouseMoved
            | NSTrackingAreaOptions::ActiveAlways
            | NSTrackingAreaOptions::InVisibleRect;
        // SAFETY: the view owns the tracking area, which it retains.
        let tracking_area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                options,
                Some(&view),
                None,
            )
        };
        view.addTrackingArea(&tracking_area);
        (view, pending_events)
    }

    fn position(&self, event: &NSEvent) -> Pos2 {
        let point: NSPoint = self.convertPoint_fromView(event.locationInWindow(), None);
        pos2(point.x as f32, point.y as f32)
    }

    fn push_button(&self, event: &NSEvent, button: PointerButton, pressed: bool) {
        let pos = self.position(event);
        self.push(Event::PointerMoved(pos));
        self.push(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    }

    fn push(&self, event: Event) {
        self.ivars().pending_events.borrow_mut().push(event);
        request_frame();
    }
}
