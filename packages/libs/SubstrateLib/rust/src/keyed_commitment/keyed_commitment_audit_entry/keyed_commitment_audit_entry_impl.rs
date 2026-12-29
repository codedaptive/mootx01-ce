use substrate_kernel::sha256;
use substrate_types::hlc::HLC;
use crate::keyed_commitment::KeyedCommitmentValue;
use super::KeyedCommitmentAuditEntry;

impl KeyedCommitmentAuditEntry {
    pub fn new(
        drawer_id: [u8; 16],
        commitment: KeyedCommitmentValue,
        tombstone_hlc: HLC,
        reason: String,
    ) -> Self {
        let id = Self::compute_id(&drawer_id, &commitment, &tombstone_hlc, &reason);
        Self { id, drawer_id, commitment, tombstone_hlc, reason }
    }

    /// Deterministic content ID so two replicas producing the same
    /// logical commitment entry produce identical IDs and the G-Set
    /// deduplicates them.
    fn compute_id(
        drawer_id: &[u8; 16],
        commitment: &KeyedCommitmentValue,
        tombstone_hlc: &HLC,
        reason: &str,
    ) -> [u8; 32] {
        let mut bytes: Vec<u8> = Vec::new();
        // Drawer id: 16 bytes.
        bytes.extend_from_slice(drawer_id);
        // HMAC bytes: 32 bytes.
        bytes.extend_from_slice(&commitment.hmac_bytes);
        // Key version: 8 bytes big-endian.
        bytes.extend_from_slice(&(commitment.key_version as u64).to_be_bytes());
        // Tombstone HLC wire bytes.
        bytes.extend_from_slice(&tombstone_hlc.wire_bytes());
        // Reason: UTF-8 with NUL terminator.
        bytes.extend_from_slice(reason.as_bytes());
        bytes.push(0);
        sha256::hash(&bytes)
    }
}
