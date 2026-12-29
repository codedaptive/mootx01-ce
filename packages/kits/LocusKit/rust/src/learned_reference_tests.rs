//! Store-level conformance tests for the `LearnedReference` noun (conformance gate I-19).
//!
//! The §2.4 operational-bitmap conformance cases (refresh_policy, drift_severity, mode,
//! source) live in `learned_reference/tests.rs`, as the `association_operational` module holds
//! the Association operational cases. This module holds the persistence round-trip, the
//! required lattice anchor, the content-field survival, and source-index resolution.
//!
//! The in-memory `InMemoryStorage` backend is ephemeral, so this module has no
//! reopen-a-SQLite-file case.

#![cfg(test)]

mod add_learned_reference;
mod get_learned_reference;
mod learned_references_from_source;
mod support;
