use substrate_kernel::sha256;
use substrate_types::content_hash::ContentHash;
use substrate_types::merkle_domain::MerkleDomain;
use substrate_types::merkle_root::MerkleRoot;

/// Hash a node's children into a MerkleRoot.
///
/// Children are sorted by UUID ascending (lexicographic over the
/// 16-byte big-endian representation) to make the roll-up
/// independent of write order.
///
/// Returns `MerkleRoot::EMPTY` when child_hashes is empty.
pub fn interior(child_hashes: &[([u8; 16], ContentHash)]) -> MerkleRoot {
    if child_hashes.is_empty() {
        return MerkleRoot::EMPTY;
    }

    let mut sorted: Vec<_> = child_hashes.to_vec();
    sorted.sort_by_key(|a| a.0);

    let mut payload = vec![MerkleDomain::INTERIOR];
    for (_, hash) in &sorted {
        payload.extend_from_slice(hash.bytes());
    }
    MerkleRoot::new(sha256::hash(&payload))
}
