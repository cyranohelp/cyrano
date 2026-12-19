use std::cell::RefCell;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::thread::JoinHandle;
use std::time::Instant;

use cyrano_ai_support_session::RequirementError;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRegisteredRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT,
    RIDEV_INPUTSINK, RIM_TYPEKEYBOARD, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
    PostThreadMessageW, RI_KEY_BREAK, RegisterClassW, SetTimer, TranslateMessage, WM_APP, WM_INPUT, WM_QUIT, WM_TIMER,
    WNDCLASSW,
};

/// The message that tells the listening thread to register its window for
/// the keyboard's raw input again.
const REGISTER_AGAIN: u32 = WM_APP;
/// How often the listening thread checks that its window still has the
/// keyboard's raw input, in milliseconds: winit's event loop takes it as it
/// starts, after the requirements are made, and the AI support session asks
/// the observer only when an answer comes, too late for the keys pressed
/// while it waited for the first one.
const REGISTRATION_CHECK_INTERVAL: u32 = 1000;

/// The generic desktop controls' usage page, and its keyboard, which name the
/// keyboard to the raw input.
const GENERIC_DESKTOP_USAGE_PAGE: u16 = 0x01;
const KEYBOARD_USAGE: u16 = 0x06;

/// When the last key press came, if one came since the listener started.
type LastKeyPressAt = Arc<Mutex<Option<Instant>>>;

thread_local! {
    /// The last key press of the listener whose thread this is.
    static HEARD_KEY_PRESS: RefCell<Option<LastKeyPressAt>> = const { RefCell::new(None) };
}

/// The listener that the observers of this process share, while one lives.
static SHARED_LISTENER: Mutex<Weak<KeyboardRawInputListener>> = Mutex::new(Weak::new());

/// Hears every key press, in any application, through the raw input of a
/// message-only window on a thread of its own, until dropped. Only one window
/// of a process receives the keyboard's raw input: the observers of the
/// process share one listener.
pub(crate) struct KeyboardRawInputListener {
    last_key_press_at: LastKeyPressAt,
    thread_id: u32,
    /// The listening thread's window, as a number, which a thread may hold
    /// while another uses it.
    window: usize,
    thread: Option<JoinHandle<()>>,
}

impl KeyboardRawInputListener {
    /// The listener of this process, started unless one runs already: a
    /// second one would take the raw input from the first.
    pub(crate) fn shared() -> Result<Arc<KeyboardRawInputListener>, RequirementError> {
        let mut shared_listener = SHARED_LISTENER.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(keyboard_raw_input_listener) = shared_listener.upgrade() {
            return Ok(keyboard_raw_input_listener);
        }
        let keyboard_raw_input_listener = Arc::new(KeyboardRawInputListener::start()?);
        *shared_listener = Arc::downgrade(&keyboard_raw_input_listener);
        Ok(keyboard_raw_input_listener)
    }

    fn start() -> Result<KeyboardRawInputListener, RequirementError> {
        let last_key_press_at = LastKeyPressAt::default();
        let (started_sender, started_receiver) = mpsc::channel();
        let heard_key_press = Arc::clone(&last_key_press_at);
        let thread = std::thread::spawn(move || listen(heard_key_press, started_sender));
        let (thread_id, window) = started_receiver
            .recv()
            .map_err(|_| RequirementError::new("Windows keyboard: the raw input's thread ended"))??;
        Ok(KeyboardRawInputListener { last_key_press_at, thread_id, window, thread: Some(thread) })
    }

    /// Registers the listening window for the keyboard's raw input again,
    /// within a moment, unless it is still the one registered: winit's event
    /// loop registers a window of its own as it starts, after the
    /// requirements are made.
    pub(crate) fn keep_registered(&self) {
        if !registered(self.window) {
            // SAFETY: a message to the listening thread, whose queue exists
            // since it made its window.
            unsafe { PostThreadMessageW(self.thread_id, REGISTER_AGAIN, 0, 0) };
        }
    }

    pub(crate) fn last_key_press_at(&self) -> Option<Instant> {
        *self.last_key_press_at.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for KeyboardRawInputListener {
    fn drop(&mut self) {
        // SAFETY: a message to the listening thread, whose queue exists since
        // it made its window.
        unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Registers `window` for the keyboard's raw input, in the background too,
/// whichever window is in front, and says whether Windows took it.
fn register(window: HWND) -> bool {
    let keyboard = RAWINPUTDEVICE {
        usUsagePage: GENERIC_DESKTOP_USAGE_PAGE,
        usUsage: KEYBOARD_USAGE,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: window,
    };
    // SAFETY: one device, of the size given.
    unsafe { RegisterRawInputDevices(&keyboard, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
}

/// Whether `window`, as a number, is the window of the process registered
/// for the keyboard's raw input.
fn registered(window: usize) -> bool {
    let device_size = size_of::<RAWINPUTDEVICE>() as u32;
    let mut device_count = 0;
    // SAFETY: a count of the process's registrations, then that many of them
    // into a buffer of that length.
    unsafe {
        GetRegisteredRawInputDevices(std::ptr::null_mut(), &mut device_count, device_size);
        let mut devices = vec![RAWINPUTDEVICE::default(); device_count as usize];
        let read = GetRegisteredRawInputDevices(devices.as_mut_ptr(), &mut device_count, device_size);
        devices.truncate(if read == u32::MAX { 0 } else { read as usize });
        devices.iter().any(|device| {
            device.usUsagePage == GENERIC_DESKTOP_USAGE_PAGE
                && device.usUsage == KEYBOARD_USAGE
                && device.hwndTarget as usize == window
        })
    }
}

/// The listening thread: its window, then its messages until it is told to
/// quit. It says its ID and its window's, or why it cannot listen, on
/// `started_sender`.
fn listen(heard_key_press: LastKeyPressAt, started_sender: Sender<Result<(u32, usize), RequirementError>>) {
    HEARD_KEY_PRESS.with(|heard| *heard.borrow_mut() = Some(heard_key_press));
    let describe = |context: &str| {
        RequirementError::new(format!("Windows keyboard: {context}: {}", std::io::Error::last_os_error()))
    };
    let class_name: Vec<u16> = "CyranoKeyboardRawInputListener".encode_utf16().chain([0]).collect();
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
        if !register(window) {
            let _ = started_sender.send(Err(describe("the keyboard's raw input")));
            DestroyWindow(window);
            return;
        }
        let _ = started_sender.send(Ok((GetCurrentThreadId(), window as usize)));
        // A timer of the thread, whose messages come with no window.
        SetTimer(std::ptr::null_mut(), 0, REGISTRATION_CHECK_INTERVAL, None);
        let mut message = MSG::default();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            let lost = message.message == WM_TIMER && message.hwnd.is_null() && !registered(window as usize);
            if (message.message == REGISTER_AGAIN || lost) && !register(window) {
                eprintln!("cyrano: {}", describe("the keyboard's raw input"));
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        DestroyWindow(window);
    }
}

unsafe extern "system" fn window_procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_INPUT && is_key_press(lparam as HRAWINPUT) {
        HEARD_KEY_PRESS.with(|heard| {
            // Set before the window that calls this exists.
            if let Some(last_key_press_at) = heard.borrow().as_ref() {
                *last_key_press_at.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
            }
        });
    }
    // SAFETY: the message as the window received it; for WM_INPUT, Windows
    // frees the raw input there.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// Whether `raw_input` is a key going down, not up.
fn is_key_press(raw_input: HRAWINPUT) -> bool {
    let mut raw_input_data = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: a buffer of the size given, large enough for a keyboard's
    // input, the only kind registered; its union is read as the keyboard's
    // only once the header says it is.
    unsafe {
        let read = GetRawInputData(
            raw_input,
            RID_INPUT,
            (&raw mut raw_input_data).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        read != u32::MAX
            && raw_input_data.header.dwType == RIM_TYPEKEYBOARD
            && u32::from(raw_input_data.data.keyboard.Flags) & RI_KEY_BREAK == 0
    }
}
