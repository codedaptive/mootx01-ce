#![cfg(feature = "amk-community-hook")]
//! The resident serve's community handler for a non-resident serve.
//!
//! Integration group: it checks that a scratch layout path is not created.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod served_community_handler_for;
