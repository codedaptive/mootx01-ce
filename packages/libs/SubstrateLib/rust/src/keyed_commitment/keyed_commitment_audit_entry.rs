use substrate_types::hlc::HLC;
use super::KeyedCommitmentValue;

mod keyed_commitment_audit_entry_impl;

/// One immutable entry in the commitment audit log.
///
/// Records that a keyed commitment was made at expunge time, proving
/// the payload existed without retaining a reversible fingerprint of
/// destroyed personal data.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyedCommitmentAuditEntry {
    /// Deterministic content hash (32-byte SHA-256) over the entry's
    /// identifying fields, used as the G-Set key for deduplication.
    pub id: [u8; 32],
    /// The drawer whose payload was committed before expunge.
    pub drawer_id: [u8; 16],
    /// The HMAC commitment value (HMAC bytes + key version).
    pub commitment: KeyedCommitmentValue,
    /// The HLC at which the tombstone was applied.
    pub tombstone_hlc: HLC,
    /// Human-readable reason for the expunge.
    pub reason: String,
}
