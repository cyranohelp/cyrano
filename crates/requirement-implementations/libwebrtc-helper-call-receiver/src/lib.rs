//! Remote support sessions with the paired helpers, and their helper
//! calls: the room of each helper's support key, through the relay server,
//! where the desktop app stays while it runs and their signaling goes, and
//! their media with LiveKit's bindings to libwebrtc: the screen's video, both
//! voices, the helper's pointer and both microphones' states.

mod ice_gathering;
mod ice_server;
mod libwebrtc_helper_call;
mod libwebrtc_helper_call_receiver;
mod libwebrtc_remote_support_session;
mod microphone_channel;
mod microphone_message;
mod open_pointer_channel;
mod paired_helpers;
mod pointer_message;
mod remote_support_session_peer;
mod remote_support_session_signaling;
mod remote_support_session_state_changes;
mod room;
mod run_remote_support_session;
mod screen_video;
mod sdp_with_candidates;
mod signal_from_helper;
mod signal_to_helper;
mod user_profile;

pub use ice_server::IceServer;
pub use libwebrtc_helper_call_receiver::LibwebrtcHelperCallReceiver;
pub use libwebrtc_remote_support_session::LibwebrtcRemoteSupportSession;
pub use paired_helpers::PairedHelpers;
pub use remote_support_session_signaling::RemoteSupportSessionSignaling;
pub use screen_video::screen_video_source::ScreenVideoSource;
pub use signal_from_helper::SignalFromHelper;
pub use signal_to_helper::SignalToHelper;
pub use user_profile::UserProfile;
