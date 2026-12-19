//! What the desktop app logs, for diagnosis: its log file, panics, the phases
//! and the commands of the AI support session.

pub(crate) mod log_file;
pub(crate) mod log_panics;
pub(crate) mod log_published_states;
pub(crate) mod logged_command_channel;
pub(crate) mod redirected_standard_error;
