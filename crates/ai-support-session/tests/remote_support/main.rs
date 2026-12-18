//! The tests of remote support: the helpers' helper calls, and the remote
//! support sessions that answer them, to their end.

#[path = "../common/mod.rs"]
mod common;
mod helper_call;
mod helper_call_at_a_step_or_an_indication;
mod helper_call_while_busy;
mod remote_support_session;
mod remote_support_session_end;
