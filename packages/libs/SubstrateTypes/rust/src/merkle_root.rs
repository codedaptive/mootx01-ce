// Typed 32-byte root hash of an interior node's children per
// node-tree integrity. MerkleRoot is semantically distinct from
// ContentHash — a root summarizes a subtree of children's
// hashes, a content hash summarizes one leaf payload. The type
// system prevents substituting one for the other.

mod merkle_root;
mod merkle_root_impl;
mod debug_for_merkle_root;
mod display_for_merkle_root;
mod merkle_root_error;
mod display_for_merkle_root_error;
mod error_for_merkle_root_error;

pub use merkle_root::MerkleRoot;
pub use merkle_root_error::MerkleRootError;

#[cfg(test)]
mod tests;
