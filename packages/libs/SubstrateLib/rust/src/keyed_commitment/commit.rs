use substrate_kernel::hkdf;
use substrate_types::merkle_domain::MerkleDomain;

use crate::merkle_hash::{canonical_leaf_bytes, MerkleVectorInput};
use super::KeyedCommitmentValue;

/// Compute a keyed commitment over a drawer's content and vectors.
///
/// The HMAC input is the canonical leaf payload bytes (the same
/// encoding merkle_hash::leaf uses) but with the COMMITMENT domain
/// tag 0x03 instead of the LEAF tag 0x00.
///
/// `drawer_id` is the 16-byte big-endian UUID representation (RFC 4122).
pub fn commit(
    key: &[u8],
    key_version: i64,
    drawer_id: &[u8; 16],
    content: &[u8],
    vectors: &[MerkleVectorInput],
) -> KeyedCommitmentValue {
    let payload = canonical_leaf_bytes(
        drawer_id,
        content,
        vectors,
        MerkleDomain::COMMITMENT,
    );
    let hmac = hkdf::hmac(key, &payload);
    KeyedCommitmentValue::new(hmac, key_version)
}
