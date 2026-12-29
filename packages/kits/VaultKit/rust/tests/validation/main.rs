//! The VaultKit validation program: tests whose result is a measurement compared
//! with a target.
//!
//! Every file in this directory is a module of this program. Cargo.toml declares it
//! with `test = false`, so the unit run leaves it out; run it with
//! `make test-one DIR=packages/kits/VaultKit/rust GROUP=validation`.
//!
//! `import_hold_bound` times the import's write transactions on a real SQLite file.
//! `common/mod.rs` and `import_hold_probe.rs` live in `tests/` and are reached by
//! `#[path]`: `common/mod.rs` is shared with the unit and integration programs,
//! `import_hold_probe.rs` with the integration program.

#[path = "../common/mod.rs"]
mod common;
#[path = "../import_hold_probe.rs"]
mod import_hold_probe;

mod import_hold_bound;
