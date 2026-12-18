//! The memory: what the desktop app remembers of each AI support session,
//! on the computer, for the memory period. Each memory record keeps what
//! the user asked, in their own words, how the AI support session ended and
//! the last session summary that the guidance model wrote, which the first
//! query of the next AI support sessions carries, and, only while the
//! memory keeps conversations, for diagnosis and the evals, its
//! conversation, screenshots included.

mod ai_support_session_age;
mod ai_support_session_ending;
mod exclude_from_backups;
mod memory;
mod memory_generation;
mod memory_record;
mod remembered_ai_support_session;
mod remembered_exchange;

pub use ai_support_session_age::AiSupportSessionAge;
pub use ai_support_session_ending::AiSupportSessionEnding;
pub use memory::Memory;
pub use memory_record::MemoryRecord;
pub use remembered_ai_support_session::RememberedAiSupportSession;
pub use remembered_exchange::RememberedExchange;
