//! `BruteForceIndex`: the slot ranges a search visits and the tombstone bit setter.

use super::*;

impl BruteForceIndex {
    /// The slot ranges a search visits: the filtered model's runs, or the whole
    /// array when the filter names no model. A model's slots sit together, so
    /// a model-scoped search touches that model's slots and no other model's.
    pub(super) fn scan_ranges(
        array: &ResidentVectorArray,
        filter: Option<&MetadataFilter>,
    ) -> Vec<std::ops::Range<usize>> {
        if let Some(f) = filter {
            if let Some(ref mid) = f.model_id {
                return array.model_runs(mid).collect();
            }
        }
        vec![0..array.count]
    }

    /// Set tombstone bit for slot `slot` in a u64 bitset.
    pub(super) fn set_tombstone_bit(words: &mut Vec<u64>, slot: usize) {
        let w = slot / 64;
        let b = slot % 64;
        while words.len() <= w {
            words.push(0);
        }
        words[w] |= 1u64 << b;
    }
}
