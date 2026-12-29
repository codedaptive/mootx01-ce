//! Store-level conformance tests for the `Association` noun (conformance gate I-19).
//!
//! The §2.4 operational-bitmap cases (signal-sources-seen bitset, decay class,
//! arity) live in the `association_operational` module (`association_operational/tests.rs`),
//! next to the Tunnel operational conformance in `tunnel_operational/tests/`. This module holds
//! the persistence round-trip, the required lattice anchor, and edge-index resolution.
//!
//! The in-memory `InMemoryStorage` backend is ephemeral, so no test here
//! reopens a persisted store.

#![cfg(test)]

mod add_association;
mod associations_from;
mod associations_to;
mod get_association;
mod support;
