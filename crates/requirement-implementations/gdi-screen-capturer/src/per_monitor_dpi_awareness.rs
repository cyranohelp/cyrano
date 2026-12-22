use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};

/// The calling thread aware of each display's DPI until this is dropped, so
/// that GDI counts in the displays' own pixels. Windows makes unaware every
/// thread of a program that declares no awareness, as a test does, and
/// captures a scaled display for it shrunk to its size at 100%. Windows 11
/// knows the context, so the call never fails.
pub(crate) struct PerMonitorDpiAwareness {
    previous_context: DPI_AWARENESS_CONTEXT,
}

impl PerMonitorDpiAwareness {
    pub(crate) fn enter() -> PerMonitorDpiAwareness {
        // SAFETY: a valid context, which applies to this thread alone.
        let previous_context = unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        PerMonitorDpiAwareness { previous_context }
    }
}

impl Drop for PerMonitorDpiAwareness {
    fn drop(&mut self) {
        // SAFETY: the context that this thread had before.
        unsafe { SetThreadDpiAwarenessContext(self.previous_context) };
    }
}
