// Typed 32-byte SHA-256 digest over a leaf payload (drawer
// content + vectors) under the node-tree model. ContentHash is semantically
// distinct from MerkleRoot — a content hash summarizes ONE
// payload, a Merkle root summarizes a subtree of children's
// hashes. The type system prevents mixing them.

mod content_hash;
mod content_hash_impl;
mod debug_for_content_hash;
mod display_for_content_hash;
mod content_hash_error;
mod display_for_content_hash_error;
mod error_for_content_hash_error;

pub use content_hash::ContentHash;
pub use content_hash_error::ContentHashError;

#[cfg(test)]
mod tests;
