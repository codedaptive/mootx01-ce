//! Canonical payload format convergence. `kg_fact_canonical_values.canonical_payload`
//! has one format: Swift `JSONEncoder` bytes of LocusKit
//! `KGFactCanonicalValue` (camelCase keys, the assertion kind as its Int raw
//! value, absent optionals omitted, keys sorted), pinned by the shared vector
//! `LocusKit/Tests/Conformance/canonical_payload_v1.json`. Rust estates written
//! before that format hold rows in the earlier Rust encoding: snake_case keys,
//! the assertion kind as a camelCase name (`"asserted"`), absent optionals as
//! `null`. Product readers refuse such a row with
//! `LocusKitError::CanonicalPayloadNeedsUpgrade`; this pass is the one place
//! that reads it.
//!
//! Every row is paged in fact-id order. A row that decodes as the shared format
//! is counted current and left alone. A Rust-format row that
//! `FactCanonicalValueStore::earlier_rust_payload_value` converts, and whose
//! identity columns match the converted value
//! (`FactCanonicalValueStore::identity_columns_match`), is written back through
//! `FactCanonicalValueStore::insert`: the payload changes, every column keeps
//! its value. Every other row is left unchanged and counted unreadable. That is
//! the same rule readers apply: they raise the upgrade error only for the rows
//! this pass rewrites and skip the rest, so after a pass no row makes a reader
//! fail. A second pass rewrites nothing.
//!
//! `kg_fact_canonical_values` syncs append-only, so a rewrite does not reach
//! peers; each device converts its own rows on its own upgrade.
//!
//! Not a format capsule: a peer still on an earlier build can sync a Rust-format
//! row in after this device converged, so `mootx01 upgrade` runs the pass on
//! every invocation before template-fact re-projection (which decodes the
//! payload and skips a row it cannot read), with only the model package install,
//! which opens no estate, between them.

mod canonical_payload_convergence_error;
mod canonical_payload_convergence_report;
mod converge_canonical_payloads;

pub use canonical_payload_convergence_error::CanonicalPayloadConvergenceError;
pub use canonical_payload_convergence_report::CanonicalPayloadConvergenceReport;
pub use converge_canonical_payloads::converge_canonical_payloads;
