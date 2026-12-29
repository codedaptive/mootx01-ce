mod keyed_commitment_value_impl;

/// The output of a keyed commitment: HMAC bytes + key version.
///
/// Carried in the expunge provenance audit entry and in
/// snapshot_attestations.key_version.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyedCommitmentValue {
    /// 32-byte HMAC-SHA256 output.
    pub hmac_bytes: [u8; 32],
    /// The key version that produced this commitment.
    pub key_version: i64,
}
