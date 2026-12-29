//! The estate-lifecycle endpoints and their JSON sidecars.
//!
//! Integration group: the endpoints read and write their sidecars and the fake estate file in a temporary directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

mod cancel;
mod create;
mod estate_lifecycle_coordinator;
mod glk_estate_opener;
mod inspect;
mod migrate;
mod open;
mod read_json;
mod recover;
mod write_json_atomically;
