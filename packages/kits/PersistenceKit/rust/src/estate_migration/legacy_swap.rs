//! `LegacySwap`: what the swap did, in this kit's shape.

use super::SiblingOutcome;

/// What the swap did, in this kit's shape: where the plaintext original lives
/// and what became of each sidelined sibling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacySwap {
    /// Where the plaintext original sits after the swap.
    pub retained_original: std::path::PathBuf,
    /// One entry per `-wal` / `-shm` sibling the swap moved aside, `-wal`
    /// before `-shm`, in the crate's `SiblingOutcome` shape. Empty when no
    /// sibling was beside the original.
    pub siblings: Vec<SiblingOutcome>,
}
