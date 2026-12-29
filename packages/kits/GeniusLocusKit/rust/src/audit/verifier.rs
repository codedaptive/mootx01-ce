// audit/verifier.rs
//
// Pure integrity check over a `UnifiedAuditLog`. The unified log has no
// prev-hash link between entries — each entry is content-addressed by a
// SHA-256 over its own fields (see `audit/log.rs`). Integrity is therefore
// two independent properties:
//
//   1. Content-hash fidelity. Recompute each entry's id from its fields via
//      `UnifiedAuditEntry::new` (the same path that minted the original id)
//      and compare to the stored id. A mismatch means the entry's bytes were
//      altered after it was minted — a tampered or corrupted entry. This is
//      the substantive check.
//   2. HLC monotonicity. Walking the log in HLC order, no entry's HLC may be
//      strictly less than its predecessor's. `ordered_entries` already sorts
//      by HLC, so this holds by construction for a well-formed log; the
//      explicit check is a defensive guard that catches a future ordering bug
//      at the source rather than downstream in the projection.
//
// Output is an `AuditChainReport` per NEURONKIT_SPEC § 9 C-4 / invariant C-12:
// on the first violation `valid == false` and `first_broken_at_millis` is the
// offending entry's HLC physical time (milliseconds since the Unix epoch).
//
// ── Date representation: millis, not `Date` ──────────────────────
// Timestamps are `i64` epoch-milliseconds, the raw `HLC.physical_time` unit; the
// substrate has no `Date` wrapper. The maintenance reader's `AuditVerdict`
// (neuron_kit) consumes `first_broken_at_millis` directly.

mod audit_chain_report;
mod audit_chain_verifier;

#[cfg(test)]
mod audit_chain_verifier_tests;

pub use audit_chain_report::AuditChainReport;
pub use audit_chain_verifier::AuditChainVerifier;
