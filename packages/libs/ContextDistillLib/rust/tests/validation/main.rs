//! The validation program for context-distill-lib: whole-bed oracle conformance
//! (against the Python oracle) and the trailer-search time bounds.
//!
//! Every file directly in this directory is a module of this program; a module with
//! shared helpers keeps its support and test files in a folder of its name. Cargo.toml
//! declares it with `test = false`, so the unit run leaves it out; run it with
//! `make test-one DIR=packages/libs/ContextDistillLib/rust GROUP=validation`.
//! Run one module's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`.

#[path = "../oracle_vectors.rs"]
mod oracle_vectors;

mod atoms_conformance;
mod complete_content_conformance;
mod conformance;
mod scanner_conformance;
mod trailer_search_linear;
mod selection_conformance;
mod v23_attributed_conformance;
