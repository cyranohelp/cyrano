use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::MainThreadMarker;

use crate::appkit::display_refresh_link::DisplayRefreshLink;
use crate::appkit::run_appkit_user_interface::run_frame;

/// A frame wanted within this long is part of an animation, and comes with a
/// refresh of the display. One wanted later comes from a timer, so that the
/// desktop app does not wake at every refresh while it waits.
const LONGEST_WAIT_ON_REFRESHES: Duration = Duration::from_millis(100);
/// A frame due this soon after a refresh comes with it: by the next refresh
/// it would be late. Half the time between two refreshes at 60 Hz.
const EARLY_FRAME_ALLOWANCE: Duration = Duration::from_millis(8);
/// Without a display link, frames come no closer than this, even when egui
/// asks for one at once.
const SHORTEST_TIMER_INTERVAL: Duration = Duration::from_micros(16_667);

static FRAME_REQUESTED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Counts the frames scheduled on a timer: only the latest one runs.
    static SCHEDULED_FRAME: Cell<u64> = const { Cell::new(0) };
    /// When the frame that waits for a refresh of the display is due.
    static FRAME_DUE_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    /// Made with the first frame that waits for a refresh. The inner `None`
    /// is a Mac without a display, where every frame comes from a timer.
    static DISPLAY_REFRESH_LINK: RefCell<Option<Option<DisplayRefreshLink>>> = const { RefCell::new(None) };
}

/// Asks for a frame as soon as the main thread is free. Any thread may ask:
/// `AiSupportSession`'s thread does when it publishes a state.
pub(crate) fn request_frame() {
    if !FRAME_REQUESTED.swap(true, Ordering::AcqRel) {
        DispatchQueue::main().exec_async(|| {
            FRAME_REQUESTED.store(false, Ordering::Release);
            run_frame();
        });
    }
}

/// After a frame, on the main thread: the next frame comes after `delay`,
/// unless one is asked for sooner. `Duration::MAX` asks for none.
pub(crate) fn schedule_frame_after(delay: Duration) {
    let scheduled_frame = SCHEDULED_FRAME.with(|scheduled_frame| {
        scheduled_frame.set(scheduled_frame.get() + 1);
        scheduled_frame.get()
    });
    let waits_for_refresh = delay <= LONGEST_WAIT_ON_REFRESHES && run_display_refresh_link(true);
    if waits_for_refresh {
        FRAME_DUE_AT.set(Some(Instant::now() + delay));
        return;
    }
    FRAME_DUE_AT.set(None);
    run_display_refresh_link(false);
    if delay == Duration::MAX {
        return;
    }
    let Ok(when) = DispatchTime::try_from(delay.max(SHORTEST_TIMER_INTERVAL)) else {
        return;
    };
    let _ = DispatchQueue::main().after(when, move || {
        if SCHEDULED_FRAME.with(Cell::get) == scheduled_frame {
            run_frame();
        }
    });
}

/// At a refresh of the display, on the main thread: runs the frame that
/// waits for it, if it is due.
pub(crate) fn display_refreshed() {
    match FRAME_DUE_AT.get() {
        Some(due_at) if Instant::now() + EARLY_FRAME_ALLOWANCE >= due_at => {
            FRAME_DUE_AT.set(None);
            run_frame();
        }
        Some(_later) => {}
        // The frame came sooner another way, and scheduled none after it.
        None => {
            run_display_refresh_link(false);
        }
    }
}

/// Starts or stops the display link, which is made when first started.
/// Whether there is one.
fn run_display_refresh_link(running: bool) -> bool {
    DISPLAY_REFRESH_LINK.with_borrow_mut(|display_refresh_link| {
        if display_refresh_link.is_none() && running {
            *display_refresh_link = Some(MainThreadMarker::new().and_then(DisplayRefreshLink::new));
        }
        match display_refresh_link {
            Some(Some(display_refresh_link)) => {
                display_refresh_link.set_running(running);
                true
            }
            Some(None) | None => false,
        }
    })
}
