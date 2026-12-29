//! The manager lane's owner-only files: the verifier file, the setup challenge and its control port.
//!
//! Integration group: it writes and reads owner-only files in a temporary directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod file_verifier_store;
mod manager_lane_listener;
#[cfg(unix)] mod manager_lane_write_deadline;
#[cfg(unix)] mod write_deadline_client;
mod os_random_bytes;
mod setup_challenge;
mod setup_control_router;
mod write_owner_only_atomically;
