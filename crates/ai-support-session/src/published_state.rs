use std::sync::{Arc, Mutex, PoisonError};

use crate::State;

type Listener = Box<dyn Fn() + Send + Sync>;

/// The AI support session's current state, shared with the user interface, which is
/// told whenever it changes.
#[derive(Clone)]
pub struct PublishedState {
    shared: Arc<Shared>,
}

struct Shared {
    state: Mutex<State>,
    listeners: Mutex<Vec<Listener>>,
}

impl PublishedState {
    pub fn new(initial_state: State) -> Self {
        PublishedState {
            shared: Arc::new(Shared { state: Mutex::new(initial_state), listeners: Mutex::new(Vec::new()) }),
        }
    }

    pub fn current(&self) -> State {
        self.shared.state.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Calls `listener` after every change, from the AI support session's thread, after
    /// the listeners added before it.
    pub fn add_listener(&self, listener: impl Fn() + Send + Sync + 'static) {
        self.shared.listeners.lock().unwrap_or_else(PoisonError::into_inner).push(Box::new(listener));
    }

    pub fn publish(&self, state: State) {
        *self.shared.state.lock().unwrap_or_else(PoisonError::into_inner) = state;
        for listener in self.shared.listeners.lock().unwrap_or_else(PoisonError::into_inner).iter() {
            listener();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::{Phase, Voice};

    #[test]
    fn publishing_calls_every_listener() {
        // Setup SUT
        let published_state =
            PublishedState::new(State { phase: Phase::Idle, voice: Voice::Silent, update_waiting: false });
        let calls = Arc::new(AtomicUsize::new(0));
        for _ in 0..2 {
            let listener_calls = Arc::clone(&calls);
            published_state.add_listener(move || {
                listener_calls.fetch_add(1, Ordering::Relaxed);
            });
        }

        // Exercise
        published_state.publish(State { phase: Phase::Transcribing, voice: Voice::Silent, update_waiting: false });

        // Verify
        assert_eq!(calls.load(Ordering::Relaxed), 2);
    }
}
