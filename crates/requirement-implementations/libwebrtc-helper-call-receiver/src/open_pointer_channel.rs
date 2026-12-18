use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::RemoteSupportSessionState;

use libwebrtc::prelude::{DataChannel, DataChannelInit, PeerConnection, RtcError};

use crate::pointer_message::PointerMessage;
use crate::remote_support_session_state_changes::RemoteSupportSessionStateChanges;
use crate::screen_video::screen_video_capture::ScreenshotSize;

/// The data channel of the helper's pointer, as the support protocol
/// names it.
const POINTER_CHANNEL_LABEL: &str = "pointer";

/// Opens the data channel on which the helper's support app sends
/// their pointer, and reports where they point to
/// `remote_support_session_state`, in the pixels of the screenshot that the
/// video last showed.
pub(crate) fn open_pointer_channel(
    peer_connection: &PeerConnection,
    remote_support_session_state: &Arc<Mutex<RemoteSupportSessionState>>,
    screenshot_size: &ScreenshotSize,
) -> Result<DataChannel, RtcError> {
    let pointer_channel = peer_connection.create_data_channel(POINTER_CHANNEL_LABEL, DataChannelInit::default())?;
    let pointer_state = Arc::clone(remote_support_session_state);
    let pointer_screenshot_size = Arc::clone(screenshot_size);
    pointer_channel.on_message(Some(Box::new(move |data_buffer| {
        // The helper's browser may send anything: a message that is
        // not a pointer is ignored.
        let Some(pointer_message) = PointerMessage::parse(data_buffer.data) else {
            return;
        };
        let screenshot_size = *pointer_screenshot_size.lock().unwrap_or_else(PoisonError::into_inner);
        let pointer = screenshot_size.and_then(|(width, height)| pointer_message.pixel_rect(width, height));
        pointer_state.lock().unwrap_or_else(PoisonError::into_inner).pointer_moved(pointer);
    })));
    Ok(pointer_channel)
}
