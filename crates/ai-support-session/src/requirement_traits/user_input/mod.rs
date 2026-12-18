//! What the AI support session reads of the user's own input in other
//! applications: the pointer, and the keys pressed.

mod key_observer;
mod pointer_observer;
mod pointer_snapshot;

pub use key_observer::KeyObserver;
pub use pointer_observer::PointerObserver;
pub use pointer_snapshot::PointerSnapshot;
