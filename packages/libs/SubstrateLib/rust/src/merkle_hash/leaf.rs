use substrate_kernel::sha256;
use substrate_types::content_hash::ContentHash;
use substrate_types::merkle_domain::MerkleDomain;
use super::{canonical_leaf_bytes, MerkleVectorInput};

/// Hash a drawer's content and vectors into a ContentHash.
///
/// Canonical byte format:
/// - MerkleDomain::LEAF (0x00)
/// - drawer id: 16 bytes big-endian UUID
/// - content: u64 BE length prefix + raw caller-supplied bytes
///   (no UTF-8 validation or NFC normalization is performed here)
/// - vectors: u32 BE count prefix, then each vector sorted by
///   (model_id ascending by UTF-8 bytes, vector_index ascending) with per-vector layout:
///   u32 BE model_id-length | model_id UTF-8 bytes | u32 BE vector_index |
///   u32 BE float-count | IEEE-754 LE floats
///
/// Vector identity (model_id, vector_index) is written into the preimage
/// before the float payload, so swapping a vector from another model or
/// slot changes the hash.
///
/// `drawer_id` is the 16-byte big-endian UUID representation (RFC 4122).
pub fn leaf(drawer_id: &[u8; 16], content: &[u8], vectors: &[MerkleVectorInput]) -> ContentHash {
    let payload = canonical_leaf_bytes(drawer_id, content, vectors, MerkleDomain::LEAF);
    ContentHash::new(sha256::hash(&payload))
}
