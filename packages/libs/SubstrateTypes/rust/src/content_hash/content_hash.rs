/// 32-byte SHA-256 content hash of a leaf payload.
///
/// ContentHash is the substrate's per-drawer integrity
/// fingerprint. It is NOT a Merkle root; see `MerkleRoot`
/// for the subtree-summary type.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContentHash {
    pub(super) bytes: [u8; 32],
}
