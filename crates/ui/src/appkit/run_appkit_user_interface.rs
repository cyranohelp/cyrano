use std::cell::RefCell;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use cyrano_ai_support_session::{Command, PublishedState};
use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSEvent, NSEventModifierFlags, NSEventType};
use objc2_foundation::NSPoint;

use crate::UserInterfaceConfiguration;
use crate::appkit::appkit_host::{AppKitHost, FrameOutcome};
use crate::appkit::frame_requests::{request_frame, schedule_frame_after};

/// What the host is made from, once the application runs.
struct HostParts {
    published_state: PublishedState,
    commands: Sender<Command>,
    user_interface_configuration: UserInterfaceConfiguration,
    configurations: Receiver<UserInterfaceConfiguration>,
    open_settings: Arc<dyn Fn() + Send + Sync>,
}

thread_local! {
    static HOST_PARTS: RefCell<Option<HostParts>> = const { RefCell::new(None) };
    static APPKIT_HOST: RefCell<Option<AppKitHost>> = const { RefCell::new(None) };
    static ENDING: RefCell<Option<Result<(), String>>> = const { RefCell::new(None) };
}

/// Runs the user interface in the desktop app's own AppKit windows, in AppKit's
/// run loop, until the tray menu ends it.
pub(crate) fn run_appkit_user_interface(
    published_state: PublishedState,
    commands: Sender<Command>,
    user_interface_configuration: UserInterfaceConfiguration,
    configurations: Receiver<UserInterfaceConfiguration>,
    open_settings: Arc<dyn Fn() + Send + Sync>,
) -> Result<(), String> {
    let main_thread_marker = MainThreadMarker::new().ok_or("the user interface must run on the main thread")?;
    let application = NSApplication::sharedApplication(main_thread_marker);
    // A menu bar desktop app: no Dock icon, and not in the application switcher.
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    HOST_PARTS.set(Some(HostParts {
        published_state,
        commands,
        user_interface_configuration,
        configurations,
        open_settings,
    }));
    // The tray icon can be made only once the application runs.
    DispatchQueue::main().exec_async(start_host);
    application.run();
    APPKIT_HOST.take();
    ENDING.take().unwrap_or(Ok(()))
}

fn start_host() {
    let Some(main_thread_marker) = MainThreadMarker::new() else {
        return;
    };
    let Some(host_parts) = HOST_PARTS.take() else {
        return;
    };
    let HostParts { published_state, commands, user_interface_configuration, configurations, open_settings } =
        host_parts;
    match AppKitHost::new(
        main_thread_marker,
        published_state,
        commands,
        user_interface_configuration,
        configurations,
        open_settings,
    ) {
        Ok(appkit_host) => {
            APPKIT_HOST.set(Some(appkit_host));
            request_frame();
        }
        Err(message) => end(main_thread_marker, Err(message)),
    }
}

/// Paints a frame of both windows, on the main thread.
pub(crate) fn run_frame() {
    let Some(main_thread_marker) = MainThreadMarker::new() else {
        return;
    };
    let frame_outcome = APPKIT_HOST.with_borrow_mut(|appkit_host| appkit_host.as_mut().map(AppKitHost::frame));
    match frame_outcome {
        Some(FrameOutcome::Continue(delay)) => schedule_frame_after(delay),
        Some(FrameOutcome::Quit) => end(main_thread_marker, Ok(())),
        None => {}
    }
}

/// Stops the run loop, so that `run_appkit_user_interface` returns `ending`.
fn end(main_thread_marker: MainThreadMarker, ending: Result<(), String>) {
    ENDING.set(Some(ending));
    let application = NSApplication::sharedApplication(main_thread_marker);
    application.stop(None);
    // The run loop notices the stop only after its next event.
    let wake_event =
        NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::ApplicationDefined,
            NSPoint::ZERO,
            NSEventModifierFlags::empty(),
            0.0,
            0,
            None,
            0,
            0,
            0,
        );
    if let Some(wake_event) = wake_event {
        application.postEvent_atStart(&wake_event, true);
    }
}
