mod gdi_screen_capturer;
#[cfg(target_os = "windows")]
mod per_monitor_dpi_awareness;
#[cfg(target_os = "windows")]
mod screen_bitmap;

pub use gdi_screen_capturer::GdiScreenCapturer;
