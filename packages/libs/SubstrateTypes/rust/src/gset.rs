// Grow-only set CRDT audit log per cookbook § 5.1.
//
// The audit log is the substrate's source of truth. Visible
// drawer state is a projection over the log; the log itself is
// append-only and CRDT-merge-safe.
//
// G-Set (grow-only set) semantics: entries can be added but
// never removed. Two replicas merge their G-Sets via set union
// and converge to the same state regardless of message order
// (cookbook § 5.4 convergence proof).
//
// Each entry carries:
//   - HLC timestamp (cookbook § 5.2) for total ordering
//   - Verb (`AuditVerb`) saying what mutation occurred
//   - Row ID + before/after field deltas
//   - Provenance (origin of the mutation)
//
// CRDT join operator: set union over entries keyed by the content-hash
// `id` the producer supplies (spec § 5.3; this crate does not recompute it).
// Idempotent because identical
// entries deduplicate; commutative and associative because set
// union is. Projection over the joined set is deterministic
// because (HLC, id) orders entries even when clocks are equal.

#[cfg(test)]
use crate::hlc::HLC;
#[cfg(test)]
use crate::fingerprint256::Fingerprint256;
#[cfg(test)]
use crate::row::RowId;

mod audit_verb;
mod audit_value;
mod audit_entry;
mod g_set_error;
mod display_for_g_set_error;
mod error_for_g_set_error;
mod g_set_audit_log;
#[cfg(feature = "serde-support")]
mod serialize_for_g_set_audit_log;
#[cfg(feature = "serde-support")]
mod deserialize_for_g_set_audit_log;
mod g_set_audit_log_impl;

pub use audit_entry::AuditEntry;
pub use audit_value::AuditValue;
pub use audit_verb::AuditVerb;
pub use g_set_audit_log::GSetAuditLog;
pub use g_set_error::GSetError;

// Convergence proof sketch (cookbook § 5.4)
//
// Assumption: each shared id identifies identical content on both replicas.
// Lemma: For any two replicas R1 and R2 of an estate with audit
// logs G1 and G2, after exchanging messages until quiescent, both
// hold identical state.
//
// Proof:
//   1. G-Set merge is set union of entries by content hash.
//   2. Set union is commutative, associative, and idempotent.
//   3. After quiescence, G1 = G2 = G1 ∪ G2 (every entry from
//      either replica is in both, dedupes by id).
//   4. Projection over G is deterministic: ordered_entries yields
//      a total (HLC, byte-lex id) order, applied to a fresh state.
//   5. Two replicas projecting the same G in the same order
//      produce the same state.   ∎
//
// Entry ids supply a byte-lex tie-break for equal HLC triples.
// The proof also relies on three properties of HLC:
//   - causality:  if A causally precedes B, HLC(A) < HLC(B)
//   - total order: any two HLCs compare unambiguously
//   - stable node IDs: the caller fixes each node ID; LocusKit derives
//     it from the manifest estate_uuid, making the tiebreaker stable

#[cfg(test)]
mod tests;
