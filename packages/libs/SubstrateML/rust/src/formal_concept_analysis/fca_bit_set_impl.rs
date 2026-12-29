//! Inherent impl of `FcaBitSet`.

use super::FcaBitSet;

impl FcaBitSet {
    /// All-zero (`all_set: false`) or all-one over exactly
    /// `bit_count` bits. The trailing partial word is masked on the
    /// all-set path so iteration and popcount never see phantom bits.
    pub(super) fn new(bit_count: usize, all_set: bool) -> Self {
        let word_count = bit_count.div_ceil(64);
        let words = if all_set {
            let mut words = vec![u64::MAX; word_count];
            let trailing = bit_count % 64;
            if trailing != 0 && word_count > 0 {
                words[word_count - 1] = (1u64 << trailing) - 1;
            }
            words
        } else {
            vec![0u64; word_count]
        };
        FcaBitSet { words, bit_count }
    }

    pub(super) fn set(&mut self, bit: usize) {
        self.words[bit / 64] |= 1u64 << (bit % 64);
    }

    pub(super) fn intersect(&mut self, other: &FcaBitSet) {
        for i in 0..self.words.len() {
            self.words[i] &= other.words[i];
        }
    }

    /// Number of set bits.
    pub(super) fn popcount(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Set bit positions, ascending — the deterministic iteration
    /// order every sorted-vector boundary derives from.
    pub(super) fn set_bits(&self) -> Vec<usize> {
        let mut bits = Vec::with_capacity(self.popcount());
        for (w, &word) in self.words.iter().enumerate() {
            let mut word = word;
            while word != 0 {
                let bit = word.trailing_zeros() as usize;
                bits.push(w * 64 + bit);
                word &= word - 1;
            }
        }
        bits
    }
}
