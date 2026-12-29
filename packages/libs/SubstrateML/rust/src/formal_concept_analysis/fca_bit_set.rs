//! `FcaBitSet`: the module's private fixed-width bitset.

// -- Bitset ---------------------------------------------------------

/// Minimal fixed-width bitset over `u64` words. Private so the
/// context and the miner share one implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FcaBitSet {
    pub(super) words: Vec<u64>,
    pub(super) bit_count: usize,
}
