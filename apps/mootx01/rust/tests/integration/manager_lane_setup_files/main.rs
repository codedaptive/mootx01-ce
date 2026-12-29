//! The `mootx01 manager-lane setup` command's file reads: the port and challenge files.
//!
//! Integration group: it reads the port and challenge files it writes in a temporary directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod owner_files;
mod read_challenge_file_as;
