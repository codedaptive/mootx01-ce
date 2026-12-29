//! The test-support scratch-path guard.
//!
//! Integration group: it creates and removes directory trees under the system temp directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod scratch_dir;
