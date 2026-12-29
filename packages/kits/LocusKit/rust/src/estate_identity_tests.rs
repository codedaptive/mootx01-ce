//! Rust gates for the estate identity key.
//!
//! Each test names its Swift twin in the contract (snake_case of the Swift
//! test name). The identity key store and its custody rules come from
//! `docs/reference/LOCUSKIT_SPEC.md` § 5, B-17 and its Rust custody paragraph.
//!
//! Key bytes never appear in an assertion message: byte comparisons use
//! `assert!` on a boolean, so a failure does not print the seed.

mod support;

mod db_key_separation;
mod failure_windows;
mod federating_open;
mod file_store_custody;
mod file_store_publish;
mod identity_folder;
mod in_memory_store;
mod race_refusal;
