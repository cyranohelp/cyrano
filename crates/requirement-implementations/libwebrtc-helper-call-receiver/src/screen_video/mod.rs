//! The screen's video of remote support sessions: where it comes from, its
//! capture and its frames.

#[cfg(target_os = "linux")]
pub(crate) mod cast_screen_video;
#[cfg(target_os = "linux")]
pub(crate) mod load_libwebrtcs_pipewire;
pub(crate) mod screen_video_capture;
pub(crate) mod screen_video_frame;
pub(crate) mod screen_video_source;
