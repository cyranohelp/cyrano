use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cyrano_ai_support_session::{Helper, HelperCall, RemoteSupportSession};
use cyrano_support_protocol::{HelperCallId, RemoteSupportSessionId, RoomContent};

use crate::room::helper_room::HelperRoom;
use crate::room::room_remote_support_session_signaling::RoomRemoteSupportSessionSignaling;
use crate::{IceServer, LibwebrtcRemoteSupportSession, PairedHelpers, ScreenVideoSource};

/// A helper call that came in their room, which replies to them
/// there.
pub(crate) struct LibwebrtcHelperCall {
    /// As the desktop app knows them, from the room's helper.
    pub(crate) helper: Helper,
    pub(crate) helper_call_id: HelperCallId,
    pub(crate) hung_up: Arc<AtomicBool>,
    pub(crate) helper_room: HelperRoom,
    pub(crate) paired_helpers: Arc<dyn PairedHelpers>,
    pub(crate) screen_video_source: ScreenVideoSource,
}

impl HelperCall for LibwebrtcHelperCall {
    fn helper(&self) -> Helper {
        self.helper.clone()
    }

    fn hung_up(&self) -> bool {
        self.hung_up.load(Ordering::Relaxed)
    }

    fn ring(&self) {
        self.helper_room.send(RoomContent::Ringing { helper_call_id: self.helper_call_id });
    }

    fn decline(self: Box<Self>) {
        self.helper_room.send(RoomContent::Declined { helper_call_id: self.helper_call_id });
    }

    fn refuse_as_busy(self: Box<Self>) {
        self.helper_room.send(RoomContent::Busy { helper_call_id: self.helper_call_id });
    }

    fn report_not_answered(self: Box<Self>) {
        self.helper_room.send(RoomContent::NotAnswered { helper_call_id: self.helper_call_id });
    }

    /// The remote support session's `open` names the helper call, so that
    /// the support app that called joins it at once; the desktop app sends
    /// the offer. A hang-up that crossed the answer ends it.
    fn answer(self: Box<Self>) -> Box<dyn RemoteSupportSession> {
        let LibwebrtcHelperCall {
            helper: _,
            helper_call_id,
            hung_up,
            helper_room,
            paired_helpers,
            screen_video_source,
        } = *self;
        Box::new(LibwebrtcRemoteSupportSession::start(
            move || {
                let user_profile = paired_helpers.user_profile()?;
                Ok(Box::new(RoomRemoteSupportSessionSignaling::new(
                    helper_room.link(),
                    RemoteSupportSessionId::generate(),
                    user_profile,
                    helper_call_id,
                    hung_up,
                )))
            },
            IceServer::default_stun_servers(),
            true,
            screen_video_source,
        ))
    }
}
