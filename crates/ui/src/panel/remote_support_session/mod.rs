//! The panels of helper calls, of the remote support sessions that answer
//! them, and of missed calls.

mod paint_helper_call_panel;
mod paint_missed_call_panel;
mod paint_voice_meter;
mod remote_support_session_panels;

pub(crate) use paint_helper_call_panel::{helper_call_height, paint_helper_call_panel};
pub(crate) use paint_missed_call_panel::{missed_call_height, paint_missed_call_panel};
pub(crate) use remote_support_session_panels::{
    paint_remote_support_session_panel, remote_support_session_animates, remote_support_session_padding,
    remote_support_session_width,
};
