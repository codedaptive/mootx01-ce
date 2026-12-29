//! The review coordinator's endpoints and routes, and its state sidecar,
//! review-state.json.
//!
//! Integration group: it reads and writes review-state.json in a temporary directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod apply_action;
mod complete_session;
mod dashboard;
mod read_state;
mod resolve_duplicate;
mod reverse_action;
mod review_dispatch;
mod review_session;
mod write_state;
