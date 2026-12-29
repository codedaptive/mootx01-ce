// merkle_hash.rs
//
// Public hash pipeline for the Merkle content-integrity tree.
//
// Four functions: leaf (drawer content + vectors), interior (subtree of
// children), interior_roots (children that are already MerkleRoots),
// tombstone (expunged payload). All four use
// substrate_kernel::sha256::hash — no new hash implementation.
//
// Domain-separated by MerkleDomain tags (0x00 leaf, 0x01 interior,
// 0x02 tombstone) prepended before hashing.
//
// The canonical byte encoding for leaf payloads is shared with
// keyed_commitment (§17): one encoding, two uses.

mod merkle_vector_input;
pub use merkle_vector_input::MerkleVectorInput;

mod leaf;
pub use leaf::leaf;

mod interior;
pub use interior::interior;

mod interior_roots;
pub use interior_roots::interior_roots;

mod tombstone;
pub use tombstone::tombstone;

mod canonical_leaf_bytes;
pub(crate) use canonical_leaf_bytes::canonical_leaf_bytes;

#[cfg(test)]
mod merkle_hash_tests;
