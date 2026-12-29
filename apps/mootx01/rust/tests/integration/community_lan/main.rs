//! The LAN coordinator, its routes and the capture ledger it counts.
//!
//! Integration group: it reads the capture ledger from a temporary directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod community_lan_coordinator;
mod lan_dispatch;
mod lan_eligibility_counts;
mod read_lan_ledger;
