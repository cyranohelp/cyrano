use cyrano_ai_support_session::RequirementError;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HBITMAP, HDC, ReleaseDC, SRCCOPY, SelectObject,
};

/// The pixels of a rectangle of the screen, in the calling thread's
/// coordinates, as RGBA rows from the top.
pub(crate) struct ScreenBitmap {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
}

impl ScreenBitmap {
    /// Copies `rect` of the screen as the display shows it: every window,
    /// the layered ones too, which `CAPTUREBLT` adds, but not the pointer,
    /// which GDI never copies.
    pub(crate) fn capture(rect: RECT) -> Result<ScreenBitmap, RequirementError> {
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        // A display's rectangle is never inverted.
        let pixel_count = width as usize * height as usize;
        let screen = ScreenDeviceContext::get()?;
        let memory = MemoryDeviceContext::compatible_with(&screen)?;
        let bitmap = Bitmap::compatible_with(&screen, width, height)?;
        // SAFETY: both device contexts and the bitmap live until the end of
        // this function, and the bitmap is deselected before it is read. An
        // error is read at once, before deselecting resets it.
        let copied = unsafe {
            let previous_object = SelectObject(memory.0, bitmap.0);
            // Null when the bitmap cannot be selected: HGDI_ERROR is a region's.
            if previous_object.is_null() {
                return Err(last_error("selecting the bitmap"));
            }
            let copied = BitBlt(memory.0, 0, 0, width, height, screen.0, rect.left, rect.top, SRCCOPY | CAPTUREBLT);
            let copied = if copied == 0 { Err(last_error("copying the screen")) } else { Ok(()) };
            SelectObject(memory.0, previous_object);
            copied
        };
        copied?;
        let mut bitmap_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Negative: rows from the top, as the screenshot's.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..BITMAPINFOHEADER::default()
            },
            ..BITMAPINFO::default()
        };
        let mut pixels = vec![0u8; pixel_count * 4];
        // SAFETY: the buffer holds `height` rows of `width` pixels of 32 bits,
        // the format that the header asks for.
        let rows = unsafe {
            GetDIBits(
                memory.0,
                bitmap.0,
                0,
                height as u32,
                pixels.as_mut_ptr().cast(),
                &mut bitmap_info,
                DIB_RGB_COLORS,
            )
        };
        if rows != height {
            return Err(last_error("reading the screen's pixels"));
        }
        // GDI's 32-bit pixels are blue, green, red and a byte that it leaves
        // undefined.
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
            pixel[3] = 0xFF;
        }
        Ok(ScreenBitmap { width: width as u32, height: height as u32, rgba: pixels })
    }
}

/// The device context of the whole screen.
struct ScreenDeviceContext(HDC);

impl ScreenDeviceContext {
    fn get() -> Result<ScreenDeviceContext, RequirementError> {
        // SAFETY: no window: the device context of the screen.
        let device_context = unsafe { GetDC(std::ptr::null_mut()) };
        if device_context.is_null() {
            return Err(last_error("the screen's device context"));
        }
        Ok(ScreenDeviceContext(device_context))
    }
}

impl Drop for ScreenDeviceContext {
    fn drop(&mut self) {
        // SAFETY: the device context that GetDC gave for no window.
        unsafe { ReleaseDC(std::ptr::null_mut(), self.0) };
    }
}

/// A device context in memory, where the screen is copied.
struct MemoryDeviceContext(HDC);

impl MemoryDeviceContext {
    fn compatible_with(screen: &ScreenDeviceContext) -> Result<MemoryDeviceContext, RequirementError> {
        // SAFETY: a valid device context.
        let device_context = unsafe { CreateCompatibleDC(screen.0) };
        if device_context.is_null() {
            return Err(last_error("a device context in memory"));
        }
        Ok(MemoryDeviceContext(device_context))
    }
}

impl Drop for MemoryDeviceContext {
    fn drop(&mut self) {
        // SAFETY: a device context that CreateCompatibleDC made.
        unsafe { DeleteDC(self.0) };
    }
}

/// A bitmap in the screen's format, which holds the copy.
struct Bitmap(HBITMAP);

impl Bitmap {
    fn compatible_with(screen: &ScreenDeviceContext, width: i32, height: i32) -> Result<Bitmap, RequirementError> {
        // SAFETY: a valid device context and a size of at least one pixel.
        let bitmap = unsafe { CreateCompatibleBitmap(screen.0, width, height) };
        if bitmap.is_null() {
            return Err(last_error("a bitmap of the screen's size"));
        }
        Ok(Bitmap(bitmap))
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: a bitmap that CreateCompatibleBitmap made, selected into no
        // device context any more.
        unsafe { DeleteObject(self.0) };
    }
}

fn last_error(context: &str) -> RequirementError {
    RequirementError::new(format!("screen capture: {context}: {}", std::io::Error::last_os_error()))
}
