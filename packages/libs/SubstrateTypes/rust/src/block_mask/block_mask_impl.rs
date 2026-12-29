use super::BlockMask;

impl BlockMask {
    /// Selects block 0 (Bitmap-LSH).
    pub const BLOCK0: BlockMask = BlockMask(0b0001);
    /// Selects block 1 (Lattice-LSH).
    pub const BLOCK1: BlockMask = BlockMask(0b0010);
    /// Selects block 2 (Lineage+Temporal).
    pub const BLOCK2: BlockMask = BlockMask(0b0100);
    /// Selects block 3 (Channel+Source).
    pub const BLOCK3: BlockMask = BlockMask(0b1000);

    /// All four blocks selected — the common case.
    pub const ALL: BlockMask = BlockMask(0b1111);

    /// No blocks selected — distance over this returns 0.
    pub const NONE: BlockMask = BlockMask(0b0000);

    /// Return the underlying u8 bit-pattern for direct use with
    /// `hamming::distance` / `hamming::similarity`.
    #[inline]
    pub fn bits(self) -> u8 {
        self.0
    }

    /// Number of blocks selected (0..=4): the popcount of the raw bits.
    #[inline]
    pub fn block_count(self) -> u32 {
        self.0.count_ones()
    }

    /// True when the mask selects every block in `other` (superset
    /// or equal).
    #[inline]
    pub fn contains(self, other: BlockMask) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Union: select blocks from both masks.
    #[inline]
    pub fn union(self, other: BlockMask) -> BlockMask {
        BlockMask(self.0 | other.0)
    }

    /// Intersection: keep only blocks selected in both masks.
    #[inline]
    pub fn intersection(self, other: BlockMask) -> BlockMask {
        BlockMask(self.0 & other.0)
    }

    /// True when no blocks are selected.
    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}
