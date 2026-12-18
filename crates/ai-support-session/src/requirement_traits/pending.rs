use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

/// The result of a slow requirement call, which the AI support session polls so that it
/// never blocks while the user may cancel.
pub struct Pending<T> {
    receiver: Receiver<T>,
}

pub(crate) enum PendingPoll<T> {
    Waiting,
    Ready(T),
    /// The work ended without a result, for example because it panicked.
    Lost,
}

impl<T: Send + 'static> Pending<T> {
    /// A result that is already available.
    pub fn ready(value: T) -> Self {
        let (sender, receiver) = mpsc::channel();
        // The receiver is alive here, so the send cannot fail.
        let _ = sender.send(value);
        Pending { receiver }
    }

    /// Runs `work` on its own thread. Its result is dropped if the AI support session no
    /// longer waits for it.
    pub fn spawn(work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            // The AI support session may have stopped waiting; the result is then unwanted.
            let _ = sender.send(work());
        });
        Pending { receiver }
    }

    /// Blocks until the result is available, for callers that may wait, such
    /// as the guidance model's evals. None when the work ended without one.
    pub fn wait(self) -> Option<T> {
        self.receiver.recv().ok()
    }

    pub(crate) fn poll(&self) -> PendingPoll<T> {
        match self.receiver.try_recv() {
            Ok(value) => PendingPoll::Ready(value),
            Err(TryRecvError::Empty) => PendingPoll::Waiting,
            Err(TryRecvError::Disconnected) => PendingPoll::Lost,
        }
    }
}
