use substrate_kernel::sha256;
use substrate_types::merkle_domain::MerkleDomain;
use substrate_types::merkle_root::MerkleRoot;

/// Hash a node's child MerkleRoots into a parent MerkleRoot.
///
/// Used at wing and estate levels where children already carry
/// MerkleRoots (not ContentHashes). Same domain tag and sort order
/// as the ContentHash overload — the hash is over the raw 32-byte
/// values regardless of type wrapper.
///
/// Returns `MerkleRoot::EMPTY` when child_roots is empty.
pub fn interior_roots(child_roots: &[([u8; 16], MerkleRoot)]) -> MerkleRoot {
    if child_roots.is_empty() {
        return MerkleRoot::EMPTY;
    }

    let mut sorted: Vec<_> = child_roots.to_vec();
    sorted.sort_by_key(|a| a.0);

    let mut payload = vec![MerkleDomain::INTERIOR];
    for (_, root) in &sorted {
        payload.extend_from_slice(root.bytes());
    }
    MerkleRoot::new(sha256::hash(&payload))
}
