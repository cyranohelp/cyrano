use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::{
    GetRegisteredRawInputDevices, RAWINPUTDEVICE, RIDEV_INPUTSINK, RegisterRawInputDevices,
};

/// The generic desktop controls' usage page, and its mouse, which name the
/// mouse to the raw input.
const GENERIC_DESKTOP_USAGE_PAGE: u16 = 0x01;
const MOUSE_USAGE: u16 = 0x02;

/// Registers `window` for the mouse's raw input, in the background too,
/// whichever window is in front, and says whether Windows took it.
pub(crate) fn register_for_mouse_raw_input(window: HWND) -> bool {
    let mouse = RAWINPUTDEVICE {
        usUsagePage: GENERIC_DESKTOP_USAGE_PAGE,
        usUsage: MOUSE_USAGE,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: window,
    };
    // SAFETY: one device, of the size given.
    unsafe { RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
}

/// Whether `window`, as a number, is the window of the process registered
/// for the mouse's raw input.
pub(crate) fn registered_for_mouse_raw_input(window: usize) -> bool {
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
                && device.usUsage == MOUSE_USAGE
                && device.hwndTarget as usize == window
        })
    }
}
