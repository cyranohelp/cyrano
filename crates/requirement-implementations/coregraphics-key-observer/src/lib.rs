//! Sees the user's key presses with CoreGraphics, which needs no
//! permission. On other systems this crate has nothing to offer and is never
//! selected.

mod coregraphics_key_observer;

pub use coregraphics_key_observer::CoreGraphicsKeyObserver;
