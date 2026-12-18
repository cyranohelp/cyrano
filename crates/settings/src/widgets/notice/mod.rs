//! The design system's notices: status lines and status discs.

mod status_disc;
mod status_line;

pub(crate) use status_disc::StatusDisc;
pub(crate) use status_line::{StatusTone, row_status_line, status_line, tone_colour};
