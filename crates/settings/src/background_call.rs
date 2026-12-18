use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use eframe::egui::Context;

/// A call that may take seconds, such as one to Cyrano's server, run off the
/// window's thread. The window repaints when it ends.
pub(crate) struct BackgroundCall<T> {
    receiver: Receiver<T>,
}

impl<T: Send + 'static> BackgroundCall<T> {
    pub(crate) fn start(context: &Context, work: impl FnOnce() -> T + Send + 'static) -> BackgroundCall<T> {
        let (sender, receiver) = mpsc::channel();
        let context = context.clone();
        thread::spawn(move || {
            // The window may have closed; the result is then unwanted.
            let _ = sender.send(work());
            context.request_repaint();
        });
        BackgroundCall { receiver }
    }

    /// The result once the call has ended: `Some(None)` if it ended without
    /// one, for example because it panicked.
    pub(crate) fn result(&self) -> Option<Option<T>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(Some(result)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
}
