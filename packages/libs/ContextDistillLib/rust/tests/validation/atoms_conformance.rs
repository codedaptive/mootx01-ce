//! Atoms subset conformance: all four v22 beds, 509 rows.
//!
//! For every oracle row the (start, end, kind, speaker) tuples of
//! `selected_source_spans` must be a subset of the atoms produced by
//! `intent_atoms(row.original)`.

mod support;

mod beds;
