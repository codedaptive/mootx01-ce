//! The user-only rules on memory acceptance and on confirming a proposal.
//!
//! An agent may propose a memory but may not make it true on its own: an
//! accept, and a confirm of a memory that is still a proposal, are the user's
//! decision. The memory mutation service refuses both for any other caller
//! binding, with the messages below (Swift's wording, byte for byte).

mod is_proposal;
mod user_only_messages;

pub use is_proposal::is_proposal;
pub use user_only_messages::{USER_ONLY_ACCEPT_MESSAGE, USER_ONLY_CONFIRM_MESSAGE};
