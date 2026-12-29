//! The community dispatch routing and listing tools for its coordinators, and
//! the contract's fixture digest.
//!
//! Integration group: its transfer and LAN coordinators read and write their sidecars and target files in temporary
//! directories, and the identity and digest cases read the contract folder from disk.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod community_dispatch;
mod contract_constants;
mod dispatch;
