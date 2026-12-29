use super::CountVector256;
use crate::fingerprint256::Fingerprint256;

impl CountVector256 {
    /// The empty count-vector: all counts zero, n zero. Identity of
    /// the fold and merge.
    pub fn zero() -> Self {
        CountVector256 { counts: [0u32; 256], n: 0 }
    }

    /// Construct from explicit counts and member count. Used for
    /// decoding a stored vector and for tests; normal construction is
    /// by `accumulate` or `merge`.
    pub fn from_parts(counts: [u32; 256], n: u32) -> Self {
        CountVector256 { counts, n }
    }

    /// Per-bit set counts, exactly 256 entries.
    pub fn counts(&self) -> &[u32; 256] {
        &self.counts
    }

    /// Member count.
    pub fn n(&self) -> u32 {
        self.n
    }

    /// Fold one fingerprint in: raise each set bit's count by one and
    /// raise n by one. The leaf step of the fold.
    pub fn accumulate(&mut self, fingerprint: &Fingerprint256) {
        for block_index in 0..4 {
            let mut word = fingerprint.block(block_index);
            let base = block_index * 64;
            while word != 0 {
                let bit = word.trailing_zeros() as usize;
                self.counts[base + bit] = self.counts[base + bit].wrapping_add(1);
                word &= word - 1; // clear lowest set bit
            }
        }
        self.n = self.n.wrapping_add(1);
    }

    /// Merge another count-vector in: add counts elementwise, add n.
    /// Commutative and associative, so a node's children fold in any
    /// order to the same result, equal to direct accumulation of every
    /// leaf under the node.
    pub fn merge(&mut self, other: &CountVector256) {
        for j in 0..256 {
            self.counts[j] = self.counts[j].wrapping_add(other.counts[j]);
        }
        self.n = self.n.wrapping_add(other.n);
    }

    /// The majority-vote engram. Bit j is set if and only if a strict
    /// majority of members have it set, `2 * c_j > n`, which is
    /// `c_j / n > 0.5`. An exact tie at half does not set the bit. This
    /// tie convention is part of the cross-port contract and is identical
    /// across every backend. An empty vector yields the zero fingerprint.
    pub fn majority_vote(&self) -> Fingerprint256 {
        let threshold = self.n as u64;
        let mut blocks = [0u64; 4];
        for j in 0..256 {
            if (self.counts[j] as u64) * 2 > threshold {
                blocks[j / 64] |= 1u64 << (j % 64);
            }
        }
        Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3])
    }

    /// The normalized profile p_j = c_j / n, 256 values in [0, 1]. An
    /// empty vector yields all zeros. Not stored; callers recompute it on
    /// demand.
    pub fn profile(&self) -> Vec<f32> {
        if self.n == 0 {
            return vec![0.0f32; 256];
        }
        let denom = self.n as f32;
        self.counts.iter().map(|&c| c as f32 / denom).collect()
    }

    /// Accumulate a slice of fingerprints into one count-vector. The
    /// reference fold the kernel layer's `count_fold_256` dispatches
    /// to; performance backends may compute the same result with a
    /// vectorized vertical counter, gated against this reference.
    pub fn fold(fingerprints: &[Fingerprint256]) -> CountVector256 {
        let mut cv = CountVector256::zero();
        for fp in fingerprints {
            cv.accumulate(fp);
        }
        cv
    }
}
