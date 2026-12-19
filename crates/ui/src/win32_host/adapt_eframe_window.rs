use windows_sys::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    BLACK_BRUSH, BeginPaint, EndPaint, FillRect, GetStockObject, HDC, InvalidateRect, PAINTSTRUCT, RDW_INTERNALPAINT,
    RedrawWindow,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWL_EXSTYLE, GWL_STYLE, GWLP_WNDPROC, GetClientRect, GetPropW, GetWindowLongPtrW, MA_NOACTIVATE,
    RemovePropW, STYLESTRUCT, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetPropW,
    SetWindowLongPtrW, SetWindowPos, WM_DISPLAYCHANGE, WM_ERASEBKGND, WM_MOUSEACTIVATE, WM_NCCALCSIZE, WM_NCDESTROY,
    WM_PAINT, WM_STYLECHANGED, WM_STYLECHANGING, WNDPROC, WS_CAPTION, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};

/// The window property that holds the window procedure that
/// `adapted_window_procedure` hands each message on to: winit's.
const NEXT_WINDOW_PROCEDURE: &str = "CyranoNextWindowProcedure";

/// Adapts `window`, one of eframe's, to the desktop app, unless it is already:
///
/// - It never takes focus: a click on it leaves the application in front
///   active, while the window receives the click. Nor does it show in the
///   taskbar or Alt+Tab. winit offers no such window, and writes every
///   window's extended styles anew whenever one of its options changes, as
///   when the overlay starts or stops letting clicks through: the window
///   procedure sees each change before it applies, and adds these styles
///   back to every one.
/// - What wgpu does not draw is transparent. wgpu presents through a
///   DirectComposition visual, above the surface that Windows keeps for what
///   GDI draws in the window, which winit makes transparent where it is
///   black, but which Windows fills with white where nothing drew, as when
///   the window grows, or stops being layered as the overlay starts catching
///   clicks. The window procedure paints it black. A window without that
///   surface would need it from its creation, which eframe does not offer.
/// - It paints again as soon as the displays change, their resolution, their
///   position or which is primary: the overlay is placed over the primary
///   display only as it paints, and paints only when something asks it to.
///   An overlay larger than the new display would cover it whole, which
///   hides the taskbar.
/// - It has no frame at all, but a popup's: winit keeps the styles of a
///   caption and a border on a window without decorations, and moves its
///   client area a pixel down, so that Windows gives it a shadow, which
///   Windows 11 draws with a border, round corners and the caption's
///   buttons. Its client area is the whole window, in the display's own
///   pixels, where the overlay draws targets.
///
/// The procedure goes ahead of winit's, rather than subclassing the window
/// through the common controls, whose functions Windows exports by name only
/// to a program whose manifest asks for their version 6.
pub(crate) fn adapt_eframe_window(window: HWND) {
    let property_name = wide(NEXT_WINDOW_PROCEDURE);
    // SAFETY: plain query of this thread's window and its property, then
    // the window's own procedure, kept in its property, replaced by a
    // function of the program that hands every message on to it, and the
    // window's own extended styles written again, through that function.
    unsafe {
        if !GetPropW(window, property_name.as_ptr()).is_null() {
            return;
        }
        let next_window_procedure = GetWindowLongPtrW(window, GWLP_WNDPROC);
        SetPropW(window, property_name.as_ptr(), next_window_procedure as HANDLE);
        SetWindowLongPtrW(window, GWLP_WNDPROC, adapted_window_procedure as *const () as isize);
        SetWindowLongPtrW(window, GWL_EXSTYLE, GetWindowLongPtrW(window, GWL_EXSTYLE));
        SetWindowLongPtrW(window, GWL_STYLE, GetWindowLongPtrW(window, GWL_STYLE));
        // Windows 11 rounds the corners of a window, and draws its border,
        // unless it is told not to; earlier systems know neither attribute.
        let corner_preference = DWMWCP_DONOTROUND;
        DwmSetWindowAttribute(
            window,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&raw const corner_preference).cast(),
            size_of_val(&corner_preference) as u32,
        );
        let border_colour = DWMWA_COLOR_NONE;
        DwmSetWindowAttribute(
            window,
            DWMWA_BORDER_COLOR as u32,
            (&raw const border_colour).cast(),
            size_of_val(&border_colour) as u32,
        );
        SetWindowPos(
            window,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
        InvalidateRect(window, std::ptr::null(), 1);
    }
}

/// The extended styles `extended_style` with those of a window that never
/// takes focus and is listed in neither the taskbar nor Alt+Tab.
fn non_activating(extended_style: u32) -> u32 {
    (extended_style | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW
}

/// The styles `style` with no frame but a popup's.
fn frameless(style: u32) -> u32 {
    (style & !(WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX)) | WS_POPUP
}

/// `text` as a NUL-terminated UTF-16 string.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Paints `area` of the surface of `device_context` black, which is
/// transparent there.
///
/// # Safety
///
/// `device_context` must be a device context of the window, valid during
/// the call.
unsafe fn paint_transparent(device_context: HDC, area: &RECT) {
    // SAFETY: as the caller says; the stock brush needs no deleting.
    unsafe { FillRect(device_context, area, GetStockObject(BLACK_BRUSH)) };
}

unsafe extern "system" fn adapted_window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let property_name = wide(NEXT_WINDOW_PROCEDURE);
    // SAFETY: the property that `adapt_eframe_window` set before it put this
    // procedure ahead of winit's, which holds winit's procedure.
    let next_window_procedure: WNDPROC = unsafe { std::mem::transmute(GetPropW(window, property_name.as_ptr())) };
    match message {
        // A click on the window activates it unless the window says no,
        // although its style says so already.
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_STYLECHANGING if wparam as i32 == GWL_EXSTYLE => {
            // SAFETY: for the extended styles, the message points at the
            // styles that are about to apply, which the window may change.
            let style_change = unsafe { &mut *(lparam as *mut STYLESTRUCT) };
            style_change.styleNew = non_activating(style_change.styleNew);
        }
        WM_STYLECHANGING if wparam as i32 == GWL_STYLE => {
            // SAFETY: as for the extended styles.
            let style_change = unsafe { &mut *(lparam as *mut STYLESTRUCT) };
            style_change.styleNew = frameless(style_change.styleNew);
        }
        // The client area, the whole window, as Windows proposes it for a
        // window without a frame: winit's would move it a pixel down.
        WM_NCCALCSIZE if wparam != 0 => return 0,
        // A window that stops being layered shows its surface again.
        WM_STYLECHANGED if wparam as i32 == GWL_EXSTYLE => {
            // SAFETY: the whole of this thread's window, painted again.
            unsafe { InvalidateRect(window, std::ptr::null(), 1) };
        }
        WM_DISPLAYCHANGE => {
            // SAFETY: a plain request to paint this thread's window, which
            // winit turns into a frame.
            unsafe { RedrawWindow(window, std::ptr::null(), std::ptr::null_mut(), RDW_INTERNALPAINT) };
        }
        WM_ERASEBKGND => {
            let mut client_rect = RECT::default();
            // SAFETY: the device context that the message gives, valid
            // while it is handled.
            unsafe {
                GetClientRect(window, &mut client_rect);
                paint_transparent(wparam as HDC, &client_rect);
            }
            return 1;
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            // SAFETY: the paint that the message asks for, ended before
            // winit's procedure handles the message, which asks wgpu for a
            // frame.
            unsafe {
                let device_context = BeginPaint(window, &mut paint);
                paint_transparent(device_context, &paint.rcPaint);
                EndPaint(window, &paint);
            }
        }
        WM_NCDESTROY => {
            // SAFETY: the window's own property, the last message it gets.
            unsafe { RemovePropW(window, property_name.as_ptr()) };
        }
        _other_message => {}
    }
    // SAFETY: the message as the window received it, for winit's procedure.
    unsafe { CallWindowProcW(next_window_procedure, window, message, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_listed_in_the_taskbar_becomes_a_tool_window_that_never_takes_focus() {
        // Exercise
        let extended_style = non_activating(WS_EX_APPWINDOW);

        // Verify
        assert_eq!(extended_style, WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW);
    }

    #[test]
    fn a_window_with_a_caption_becomes_a_popup_without_a_frame() {
        // Exercise
        let style = frameless(WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MAXIMIZEBOX);

        // Verify
        assert_eq!(style, WS_POPUP);
    }
}
