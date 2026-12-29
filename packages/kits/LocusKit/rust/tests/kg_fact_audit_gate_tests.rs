//! Gate tests — `withdraw_kg_fact` routes through `audit_gate::admit`
//! (verb Retract, active → withdrawn) and writes a sealed audit row.
//!
//! ## Four cases, two backends for Cases 1 and 3
//!
//! Case 1 (InMemory + SQLite): NON-UUID id, ANCHORED — exercises the SHA-256
//!   branch of `deterministic_row_key` and the `udc_qid` lattice-anchor branch.
//!   `Uuid::parse_str(FACT_ID_NON_UUID).is_err()` is asserted in each test body
//!   so a reader can see the SHA-256 branch is the one under test. A change in
//!   either branch fails this case.
//!
//! Case 2 (InMemory): UUID id — exercises the UUID passthrough branch of
//!   `deterministic_row_key`. row_id must equal the original UUID unchanged.
//!
//! Case 3 (InMemory + SQLite): UNANCHORED — empty `source_drawer_id` produces
//!   a null anchor; both `udc_code` and `qid_pointer` must be 0.
//!
//! Case 4 (InMemory): Anchor drawer absent — `source_drawer_id` names a drawer
//!   not in the estate; retirement must succeed with a null anchor rather than
//!   panicking or returning an error.
//!
//! Validation (InMemory): empty `changed_by` is rejected by the input guard.
//!
//! The tests live in `kg_fact_audit_gate_tests/`, one file per behaviour; `support.rs` holds their shared setup.

mod support;
mod non_uuid_id_anchored_inmemory;
mod non_uuid_id_anchored_sqlite;
mod uuid_id_passthrough;
mod unanchored;
mod absent_source_drawer;
mod empty_changed_by;
