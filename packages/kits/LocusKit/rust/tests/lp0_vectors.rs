//! LP-0 conformance vector runner for the LocusKit Rust port.
//!
//! Reads the four JSON vector files from
//! `[REDACTED]/test-harness/vectors/locuskit/`
//! and replays each case against a fresh in-memory Estate, asserting that the Rust
//! port produces identical observable behaviour to the Swift reference implementation.
//!
//! ## Vector schema
//!
//! Each file contains `cases[]`; each case has:
//! - `inputs.ops[]`: a sequence of operations to replay in order
//! - `expected_output.observations[]`: a sequence of assertions to
//!   verify in order, consuming one observation per operation result
//!
//! ## Runner semantics
//!
//! Each case gets a fresh estate (InMemoryDrawerStore — which allocates its
//! own InMemoryStorage — + Estate::create). A `Vec<Drawer>` tracks captured
//! drawers so `drawerIndex` ops can reference them by position. A typed
//! `Arc<InMemoryDrawerStore>` is kept alongside the `Estate` for direct
//! store access (tunnels, kg_facts, peek).
//!
//! Timestamps: `now` is 1_700_000_000 (a fixed epoch value) incremented
//! by 1 for each op to give a strict ordering without system-clock calls
//! (deterministic-clock rule per CLAUDE.md).
//!
//! The file is a runner, not a vector table. Its pieces live under
//! `lp0_vectors/`: the four entry points in `vector_files.rs`, the case replay
//! in `run_case.rs`, and the file reader, path resolver and JSON field helpers
//! in `support.rs`.

mod support;
mod vector_files;
mod run_case;
