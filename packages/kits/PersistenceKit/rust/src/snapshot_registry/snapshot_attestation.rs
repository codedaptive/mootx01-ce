//! SnapshotAttestation: a row of the `snapshot_attestations` table.

use super::SnapshotId;

/// A row in the `snapshot_attestations` table.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotAttestation {
    pub snapshot_id: SnapshotId,
    pub subject_kind: String,
    pub subject_id: String,
    pub merkle_root: String,
    /// HMAC key version if this attestation is commitment-bearing (§17).
    pub key_version: Option<i64>,
}
