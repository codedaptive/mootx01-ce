// keyed_commitment.rs
//
// Public keyed-commitment API for expunge provenance.
//
// Computes HMAC-SHA256 over the canonical leaf payload bytes (the same
// encoding merkle_hash::leaf uses), keyed by an estate-held secret.
// Domain-separated from the plain leaf hash by the COMMITMENT tag 0x03
// (vs LEAF 0x00).
//
// HMAC-SHA256 comes from substrate_kernel::hkdf::hmac; there is no
// separate HMAC implementation here. The byte layout is a conformance
// contract: the pinned vector in the module's tests fails if it changes.

mod keyed_commitment_value;
pub use keyed_commitment_value::KeyedCommitmentValue;

mod commit;
pub use commit::commit;

mod keyed_commitment_audit_entry;
pub use keyed_commitment_audit_entry::KeyedCommitmentAuditEntry;

mod commitment_audit_log;
pub use commitment_audit_log::CommitmentAuditLog;

#[cfg(test)]
mod keyed_commitment_tests;
