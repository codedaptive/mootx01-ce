//! Five-level ancestor chain proof: flat drawers wired into a deep
//! outline via `Parent` tunnels, showing that the containment tree
//! (parent_node_id) and the outline graph (typed parent edges) are orthogonal.
//!
//! Runs against both InMemory and SQLite backends.
//!
//! The tests live under `outline_proof_tests/`, one file per outline behaviour, each with its
//! generic runner and its InMemory and SQLite tests; the shared helpers are in `support.rs`.

mod support;
mod ancestors;
mod children;
mod reparent;
mod one_parent_per_child;
mod arc_forwards;
