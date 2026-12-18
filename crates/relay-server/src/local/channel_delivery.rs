use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, MutexGuard};

use cyrano_support_protocol::ServerMessage;

use crate::{ConnectionId, RelayDelivery};

/// The local server's delivery: the text of each message, on the channel of
/// its connection's thread, which writes it to the socket.
#[derive(Default)]
pub(crate) struct ChannelDelivery {
    senders: Mutex<HashMap<ConnectionId, Sender<String>>>,
}

impl ChannelDelivery {
    /// The channel of a new connection's messages.
    pub(crate) fn register(&self, connection_id: &ConnectionId) -> Receiver<String> {
        let (sender, receiver) = channel();
        self.senders().insert(connection_id.clone(), sender);
        receiver
    }

    pub(crate) fn unregister(&self, connection_id: &ConnectionId) {
        self.senders().remove(connection_id);
    }

    /// Drops every connection's channel, which ends its thread.
    pub(crate) fn drop_connections(&self) {
        self.senders().clear();
    }

    fn senders(&self) -> MutexGuard<'_, HashMap<ConnectionId, Sender<String>>> {
        // Every change to the map completes under the lock, so a thread
        // that panicked holding it left it whole.
        self.senders.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl RelayDelivery for ChannelDelivery {
    async fn deliver(&self, connection_id: &ConnectionId, message: &ServerMessage) -> bool {
        let Some(sender) = self.senders().get(connection_id).cloned() else {
            return false;
        };
        let text = serde_json::to_string(message).expect("a server message as JSON");
        sender.send(text).is_ok()
    }
}
