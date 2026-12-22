use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::thread::JoinHandle;

use cyrano_ai_support_session::RequirementError;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::{GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTHEADER, RID_INPUT, RIM_TYPEMOUSE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
    PostThreadMessageW, RegisterClassW, TranslateMessage, WM_APP, WM_INPUT, WM_QUIT, WNDCLASSW,
};

use crate::mouse_buttons::BUTTON_COUNT;
use crate::mouse_raw_input::{register_for_mouse_raw_input, registered_for_mouse_raw_input};

/// The message that tells the listening thread to register its window for
/// the mouse's raw input again.
const REGISTER_AGAIN: u32 = WM_APP;

/// The raw input's flag of each physical button's press, in the order of the
/// press counts.
const PRESS_FLAGS: [u16; BUTTON_COUNT] = [0x0001, 0x0004, 0x0010, 0x0040, 0x0100];

/// How many times each physical button has been pressed since the listener
/// started, wrapping around at its maximum.
type PressCounts = Arc<[AtomicU32; BUTTON_COUNT]>;

thread_local! {
    /// The press counts of the listener whose thread this is.
    static HEARD_PRESSES: RefCell<Option<PressCounts>> = const { RefCell::new(None) };
}

/// The listener that the observers of this process share, while one lives.
static SHARED_LISTENER: Mutex<Weak<RawInputListener>> = Mutex::new(Weak::new());

/// Counts every press of the mouse's buttons, wherever the pointer is,
/// through the raw input of a message-only window on a thread of its own,
/// until dropped. The raw input only listens: unlike a low-level mouse hook,
/// it sits in no event's way, and Windows never drops it for being slow.
/// Only one window of a process receives the mouse's raw input: the
/// observers of the process share one listener, and nothing else in the
/// desktop app may register for it.
pub(crate) struct RawInputListener {
    press_counts: PressCounts,
    thread_id: u32,
    /// The listening thread's window, as a number, which a thread may hold
    /// while another uses it.
    window: usize,
    thread: Option<JoinHandle<()>>,
}

impl RawInputListener {
    /// The listener of this process, started unless one runs already. A
    /// second one would take the raw input from the first, as when a new
    /// configuration makes new requirements while an AI support session
    /// still polls the observer of the old ones.
    pub(crate) fn shared() -> Result<Arc<RawInputListener>, RequirementError> {
        let mut shared_listener = SHARED_LISTENER.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(raw_input_listener) = shared_listener.upgrade() {
            return Ok(raw_input_listener);
        }
        let raw_input_listener = Arc::new(RawInputListener::start()?);
        *shared_listener = Arc::downgrade(&raw_input_listener);
        Ok(raw_input_listener)
    }

    fn start() -> Result<RawInputListener, RequirementError> {
        let press_counts = PressCounts::default();
        let (started_sender, started_receiver) = mpsc::channel();
        let heard_presses = Arc::clone(&press_counts);
        let thread = std::thread::spawn(move || listen(heard_presses, started_sender));
        let (thread_id, window) = started_receiver
            .recv()
            .map_err(|_| RequirementError::new("Windows pointer: the raw input's thread ended"))??;
        Ok(RawInputListener { press_counts, thread_id, window, thread: Some(thread) })
    }

    /// Registers the listening window for the mouse's raw input again,
    /// within a moment, unless it is still the one registered. Windows
    /// gives it to the window of the process that registered last, and
    /// a registration that another window removes removes this one too:
    /// winit's event loop registers a window of its own as it starts, after
    /// the requirements are made.
    pub(crate) fn keep_registered(&self) {
        if !registered_for_mouse_raw_input(self.window) {
            // SAFETY: a message to the listening thread, whose queue exists
            // since it made its window.
            unsafe { PostThreadMessageW(self.thread_id, REGISTER_AGAIN, 0, 0) };
        }
    }

    /// How many times each physical button has been pressed since the
    /// listener started, in the order of `mouse_buttons`.
    pub(crate) fn press_counts(&self) -> [u32; BUTTON_COUNT] {
        std::array::from_fn(|button| self.press_counts[button].load(Ordering::Relaxed))
    }
}

impl Drop for RawInputListener {
    fn drop(&mut self) {
        // SAFETY: a message to the listening thread, whose queue exists since
        // it made its window.
        unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The listening thread: its window, then its messages until it is told to
/// quit. It says its ID and its window's, or why it cannot listen, on
/// `started_sender`.
fn listen(heard_presses: PressCounts, started_sender: Sender<Result<(u32, usize), RequirementError>>) {
    HEARD_PRESSES.with(|heard| *heard.borrow_mut() = Some(heard_presses));
    let describe = |context: &str| {
        RequirementError::new(format!("Windows pointer: {context}: {}", std::io::Error::last_os_error()))
    };
    let class_name: Vec<u16> = "CyranoMouseRawInputListener".encode_utf16().chain([0]).collect();
    // SAFETY: the class's strings outlive the window, which this thread
    // destroys before it ends; the message structure is the loop's own.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let window_class = WNDCLASSW {
            lpfnWndProc: Some(window_procedure),
            hInstance: instance,
            lpszClassName: class_name.as_ptr(),
            ..WNDCLASSW::default()
        };
        // A class stays registered until the process ends: a listener started
        // again finds it there.
        RegisterClassW(&window_class);
        let window = CreateWindowExW(
            0,
            class_name.as_ptr(),
            std::ptr::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if window.is_null() {
            let _ = started_sender.send(Err(describe("the raw input's window")));
            return;
        }
        if !register_for_mouse_raw_input(window) {
            let _ = started_sender.send(Err(describe("the mouse's raw input")));
            DestroyWindow(window);
            return;
        }
        let _ = started_sender.send(Ok((GetCurrentThreadId(), window as usize)));
        let mut message = MSG::default();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            if message.message == REGISTER_AGAIN && !register_for_mouse_raw_input(window) {
                eprintln!("cyrano: {}", describe("the mouse's raw input"));
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        DestroyWindow(window);
    }
}

unsafe extern "system" fn window_procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_INPUT {
        count_presses(lparam as HRAWINPUT);
    }
    // SAFETY: the message as the window received it; for WM_INPUT, Windows
    // frees the raw input there.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// Counts each press that `raw_input` reports.
fn count_presses(raw_input: HRAWINPUT) {
    let mut raw_input_data = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: a buffer of the size given, large enough for a mouse's input,
    // the only kind registered; its union is read as the mouse's only once
    // the header says it is.
    let button_flags = unsafe {
        let read = GetRawInputData(
            raw_input,
            RID_INPUT,
            (&raw mut raw_input_data).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        if read == u32::MAX || raw_input_data.header.dwType != RIM_TYPEMOUSE {
            return;
        }
        raw_input_data.data.mouse.Anonymous.Anonymous.usButtonFlags
    };
    HEARD_PRESSES.with(|heard| {
        // Set before the window that calls this exists. Were it not, a
        // panic here could not unwind out of the window procedure.
        let Some(press_counts) = heard.borrow().clone() else {
            return;
        };
        for (button, press_flag) in PRESS_FLAGS.into_iter().enumerate() {
            if button_flags & press_flag != 0 {
                // Wraps around at its maximum.
                press_counts[button].fetch_add(1, Ordering::Relaxed);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listener_asked_for_while_one_runs_is_that_one() {
        // Setup SUT
        let raw_input_listener = RawInputListener::shared().unwrap();

        // Exercise
        let second_raw_input_listener = RawInputListener::shared().unwrap();

        // Verify
        assert!(Arc::ptr_eq(&raw_input_listener, &second_raw_input_listener));
    }
}
