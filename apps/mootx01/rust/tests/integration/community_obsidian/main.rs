//! The Obsidian coordinator's endpoints, their routes and its service lifecycle, its sidecars
//! and the vault note count.
//!
//! Integration group: it reads and writes the Obsidian sidecars and a vault folder in a temporary directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod community_obsidian_coordinator;
mod count_vault_notes;
mod obsidian_dispatch;
mod obsidian_reads;
mod obsidian_recovery;
mod obsidian_service;
mod obsidian_switches;
mod write_obsidian_sidecar;
