//! The unit test program for context-distill-lib.
//!
//! Every file directly in tests/ is a module of this program instead of its own
//! executable, so a change relinks one program, not one per file. tests/validation/
//! is the separate validation program (tests/validation/main.rs). A module with
//! shared helpers is a thin root file whose support and test files sit in
//! tests/<module>/. A new test file is added here as `mod <file>;`, or in its
//! module's root; autotests is off in Cargo.toml, so a file that is not listed does
//! not run. Run one module's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`.

mod oracle_vectors;

mod atoms_conformance;
mod complete_content_conformance;
mod complete_dispatch;
mod conformance;
mod determinism;
mod g16_behaviour;
mod g16_oracle_parity;
mod learned_compression_join;
mod learned_compression_labels;
mod learned_evidence_compression;
mod passage_views;
mod python_whitespace_parity;
mod scanner_conformance;
mod scanner_oracle_parity;
mod selection_budget;
mod structured_whitespace_parity;
mod v23_attributed_conformance;
