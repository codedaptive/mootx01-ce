// algorithm.rs: `Algorithm`, the top-k algorithm selector.

// MARK: — Algorithm selector

/// Algorithm choice for `InvertedIndex::top_k`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    /// WAND with global max-impact upper bounds (§2.3).
    Wand,
    /// Block-Max WAND with per-block tighter upper bounds (§2.7).
    BlockMaxWand,
}
