use super::Fingerprint256;

// ─────────────────────────────────────────────────────────────────
// Block combinators. Each is pure over the four `u64` blocks; no
// kernel dispatch happens here. Hardware-accelerated backends may
// override the consumers that call these.
// ─────────────────────────────────────────────────────────────────

impl Fingerprint256 {
    /// Apply a binary block operation pairwise across two
    /// fingerprints. The operator is invoked on each of the four
    /// `(self.blockN, other.blockN)` pairs.
    ///
    /// Used by `bitwise::intersect`, `bitwise::difference`, the full-block
    /// path of `hamming::distance`, `jaccard::similarity`, `zip4_batch`, and
    /// `reduce4`.
    #[inline]
    pub fn zip4<F: Fn(u64, u64) -> u64>(&self, other: &Self, op: F) -> Self {
        Self::new(
            op(self.block0, other.block0),
            op(self.block1, other.block1),
            op(self.block2, other.block2),
            op(self.block3, other.block3),
        )
    }

    /// Reduce a sequence of fingerprints with a binary block
    /// operator. The fold starts from `Fingerprint256::ZERO`, which is the
    /// identity only for `|` and `^`. Do not pass `&`: starting from ZERO
    /// makes every result ZERO, so this does not compute an intersection.
    #[inline]
    pub fn reduce4<I, F>(iter: I, op: F) -> Self
    where
        I: IntoIterator<Item = Self>,
        F: Fn(u64, u64) -> u64,
    {
        iter.into_iter()
            .fold(Self::ZERO, |acc, x| acc.zip4(&x, &op))
    }

    /// Apply a unary block operation to each of the four blocks.
    #[inline]
    pub fn map4<F: Fn(u64) -> u64>(&self, op: F) -> Self {
        Self::new(
            op(self.block0),
            op(self.block1),
            op(self.block2),
            op(self.block3),
        )
    }

    /// Population count over all 256 bits.
    #[inline]
    pub fn popcount(&self) -> u32 {
        self.block0.count_ones()
            + self.block1.count_ones()
            + self.block2.count_ones()
            + self.block3.count_ones()
    }
}
