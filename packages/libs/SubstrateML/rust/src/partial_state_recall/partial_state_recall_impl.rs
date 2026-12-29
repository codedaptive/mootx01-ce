// partial_state_recall/partial_state_recall_impl.rs
//
// Inherent impl of `PartialStateRecall`.

use std::collections::HashSet;

use substrate_types::RowId;
use substrate_types::fingerprint256::Fingerprint256;

use super::PartialStateRecall;

impl PartialStateRecall {
    /// Score a single row against an anchor under the match-and-
    /// differ block constraints.
    ///
    /// Panics in every build profile (`assert!`, not `debug_assert!`) if any
    /// block ID is outside {0, 1, 2, 3}.
    pub fn score(
        row_fingerprint: Fingerprint256,
        anchor: Fingerprint256,
        match_blocks: &HashSet<u8>,
        differ_blocks: &HashSet<u8>,
    ) -> f64 {
        assert!(
            match_blocks.iter().all(|&b| b <= 3),
            "match_blocks IDs must be in domain {{0, 1, 2, 3}}"
        );
        assert!(
            differ_blocks.iter().all(|&b| b <= 3),
            "differ_blocks IDs must be in domain {{0, 1, 2, 3}}"
        );
        if match_blocks.is_empty() || differ_blocks.is_empty() {
            return 0.0;
        }
        let match_total_bits = 64.0 * match_blocks.len() as f64;
        let differ_total_bits = 64.0 * differ_blocks.len() as f64;
        let match_d = Self::hamming_blocks(row_fingerprint, anchor, match_blocks) as f64;
        let differ_d = Self::hamming_blocks(row_fingerprint, anchor, differ_blocks) as f64;
        let match_score = 1.0 - (match_d / match_total_bits);
        let differ_score = differ_d / differ_total_bits;
        match_score * differ_score
    }

    /// Top-K rows by descending partial-match score.
    pub fn top_k(
        anchor: Fingerprint256,
        rows: &[(RowId, Fingerprint256)],
        match_blocks: &HashSet<u8>,
        differ_blocks: &HashSet<u8>,
        k: usize,
    ) -> Vec<(RowId, f64)> {
        let mut scored: Vec<(RowId, f64)> = rows
            .iter()
            .map(|(id, fp)| {
                let s = Self::score(*fp, anchor, match_blocks, differ_blocks);
                (*id, s)
            })
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(k);
        scored
    }

    /// Hamming distance over a block subset.
    #[inline]
    pub fn hamming_blocks(
        a: Fingerprint256,
        b: Fingerprint256,
        blocks: &HashSet<u8>,
    ) -> u32 {
        let mut d = 0u32;
        if blocks.contains(&0) { d += (a.block0 ^ b.block0).count_ones(); }
        if blocks.contains(&1) { d += (a.block1 ^ b.block1).count_ones(); }
        if blocks.contains(&2) { d += (a.block2 ^ b.block2).count_ones(); }
        if blocks.contains(&3) { d += (a.block3 ^ b.block3).count_ones(); }
        d
    }
}
