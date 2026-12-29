//! Validation-group program: tests whose result is a measurement compared with a
//! target. A split module's moved tests live in tests/validation/<name>.rs under
//! the unit half's module name, declared with a plain `mod`. The helper modules
//! are the same files tests/main.rs uses, compiled again into this program.

// Link the vendored SQLCipher engine even though its crate exports no Rust items.
extern crate sqlcipher;

#[path = "../scratch/mod.rs"]
mod scratch;
#[path = "../support/hermetic_config.rs"]
mod hermetic_config;
#[path = "../support/open_transient_mount.rs"]
mod open_transient_mount;
mod estate_host_tests;
