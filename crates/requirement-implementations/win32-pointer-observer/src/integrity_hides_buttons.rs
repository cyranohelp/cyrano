use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    TokenIntegrityLevel,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// Whether Windows hides the mouse's buttons from this process now: User
/// Interface Privilege Isolation shows a process every button up while the
/// window in front belongs to a process of a higher integrity level, such as
/// a program that the user runs as an administrator after the prompt of User
/// Account Control. A window in front whose process does not let this one
/// read its integrity level counts as hiding them. With no window in front,
/// as while the front one changes, nothing is hidden.
///
/// It misses the click that brings such a window to the front from behind
/// another, whose release Windows already hides, and a program of the same
/// integrity level that takes the input for itself, such as one with UI
/// access: those clicks go unseen without an error.
pub(crate) fn integrity_hides_buttons() -> bool {
    // SAFETY: plain queries, and a handle closed once read.
    unsafe {
        let foreground_window = GetForegroundWindow();
        if foreground_window.is_null() {
            return false;
        }
        let mut foreground_process_id = 0;
        GetWindowThreadProcessId(foreground_window, &mut foreground_process_id);
        if foreground_process_id == std::process::id() {
            return false;
        }
        let foreground_process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, foreground_process_id);
        if foreground_process.is_null() {
            return true;
        }
        let foreground_integrity_level = integrity_level(foreground_process);
        CloseHandle(foreground_process);
        // The pseudo-handle of this process needs no closing.
        match (foreground_integrity_level, integrity_level(GetCurrentProcess())) {
            (Some(foreground_integrity_level), Some(own_integrity_level)) => {
                foreground_integrity_level > own_integrity_level
            }
            (None, _) | (_, None) => true,
        }
    }
}

/// The integrity level of `process`, the last subauthority of its token's
/// mandatory label, such as 0x2000 for medium and 0x3000 for high, or `None`
/// when Windows does not let this process read it.
///
/// # Safety
///
/// `process` is a handle of a process with the right to query it.
unsafe fn integrity_level(process: HANDLE) -> Option<u32> {
    let mut token = std::ptr::null_mut();
    // SAFETY: a valid process handle, and a token handle closed once read.
    unsafe {
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        // The label, and the SID that it points to, which follows it: aligned
        // for the label, and larger than any SID.
        let mut label_buffer = [0u64; 16];
        let mut label_size = 0;
        let read = GetTokenInformation(
            token,
            TokenIntegrityLevel,
            label_buffer.as_mut_ptr().cast(),
            size_of_val(&label_buffer) as u32,
            &mut label_size,
        );
        CloseHandle(token);
        if read == 0 {
            return None;
        }
        let label_sid = (*label_buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let subauthority_count = *GetSidSubAuthorityCount(label_sid);
        Some(*GetSidSubAuthority(label_sid, u32::from(subauthority_count) - 1))
    }
}
