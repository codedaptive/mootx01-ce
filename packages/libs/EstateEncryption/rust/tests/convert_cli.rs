//! Integration tests for the `convert` example (`examples/convert.rs`).
//!
//! `convert <source> <dest> <key-hex>` is the cross-port conformance entry point.
//! Its key contract: a malformed key is refused with one fixed stderr line and
//! exit status 2, before the source is exported and before the destination is
//! created. A valid key exports the source and prints the destination's
//! verification counts. A destination the export refuses (the source itself, or
//! anything already at its path, or on a case-insensitive volume a case variant
//! of an absent source sibling) exits 1 with the refusal line on stderr, and
//! leaves the source and the existing file as they were. A count that fails after a
//! successful export exits 1, prints the error on stderr and removes the destination.
//! These tests run the built binary as a child process, so a panic, a wrong exit
//! status, or a stray stdout line is seen the way a caller of the CLI sees it.
//!
//! Run them with `make test-convert-cli`, which builds the example
//! (`estate-encryption-examples`) first. This file is the `convert_cli` module of the
//! `main` test program (`tests/main.rs`); the filter that selects its tests is
//! `--test main convert_cli::`. A `make test-one` run builds the example
//! too, because a full `cargo test` builds examples. A `--test main convert_cli::` filter
//! run outside make does not build it, so it finds only a binary that an earlier
//! run left behind. A missing binary fails the test; it never skips it.
//!
//! The tests are split by behaviour into the modules below; the binary locator, the scratch
//! directory, the source fixture and the checks they share are in `support`.

mod support;

mod case_variant_sibling;
mod count_failure;
mod destination_refusal;
mod key_refusal;
mod missing_binary;
mod valid_key;
