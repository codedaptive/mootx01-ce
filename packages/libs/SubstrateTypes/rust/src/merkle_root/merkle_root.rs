/// 32-byte Merkle root hash of a subtree (room, wing, or estate).
///
/// MerkleRoot is the substrate's per-node integrity summary.
/// It is NOT a content hash; see `ContentHash` for the leaf
/// payload digest.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct MerkleRoot {
    pub(super) bytes: [u8; 32],
}
