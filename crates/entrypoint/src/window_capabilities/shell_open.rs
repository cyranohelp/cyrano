/// Opens `target`, a URI or a file, as Windows's shell opens what the user
/// clicks: a page of Settings for an `ms-settings:` URI.
pub(crate) fn shell_open(target: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (operation, file) = (wide("open"), wide(target));
    // SAFETY: two NUL-terminated UTF-16 strings that outlive the call, and no
    // owner window, parameters or directory.
    let instance = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Not a handle: a code, which is greater than 32 when the shell opened it.
    let code = instance as isize;
    if code > 32 { Ok(()) } else { Err(format!("{target}: error {code}")) }
}
