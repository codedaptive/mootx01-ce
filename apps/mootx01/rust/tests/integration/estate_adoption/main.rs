//! Estate adoption before catalog open.
//!
//! Integration group: exercises adoption and catalog creation on the real filesystem.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs does.
extern crate sqlcipher;

mod support;
mod adopt_before_catalog_open;
mod adopts_before_open;
mod catalog;
