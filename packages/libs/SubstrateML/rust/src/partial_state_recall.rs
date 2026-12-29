// partial_state_recall.rs
//
// Partial-state recall per cookbook § 8.8.
//
// Input validation convention:
// Block IDs must be in the domain {0, 1, 2, 3}. An out-of-domain
// block ID corrupts the denominator (counted) without contributing
// to the Hamming distance (ignored by hamming_blocks), producing
// silently wrong scores. `assert!` is used consistently with `hamming_nn.rs` (`assert!(k > 0)`).
// `k` in `top_k` is `usize`, so negative k cannot occur.

mod partial_state_recall_impl;

pub struct PartialStateRecall;

#[cfg(test)]
use std::collections::HashSet;
#[cfg(test)]
use substrate_types::RowId;
#[cfg(test)]
use substrate_types::fingerprint256::Fingerprint256;

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[u8]) -> HashSet<u8> {
        items.iter().copied().collect()
    }

    fn fp(b0: u64, b1: u64, b2: u64, b3: u64) -> Fingerprint256 {
        Fingerprint256::new(b0, b1, b2, b3)
    }

    #[test]
    fn identical_scores_zero() {
        // Row identical to anchor fails the differ constraint.
        let anchor = fp(0xFF, 0xAA, 0xBB, 0xCC);
        let s = PartialStateRecall::score(anchor, anchor, &set(&[0, 1]), &set(&[2, 3]));
        assert_eq!(s, 0.0);
    }

    #[test]
    fn complement_scores_zero() {
        // Row with every bit flipped fails the match constraint.
        let anchor = fp(0xFF, 0xAA, 0xBB, 0xCC);
        let inverse = fp(!0xFF, !0xAA, !0xBB, !0xCC);
        let s = PartialStateRecall::score(inverse, anchor, &set(&[0, 1]), &set(&[2, 3]));
        assert_eq!(s, 0.0);
    }

    #[test]
    fn ideal_partial_match() {
        // Match perfectly on blocks 0+1, differ maximally on blocks 2+3.
        let anchor = fp(0xFF, 0xAA, 0x00, 0x00);
        let row = fp(0xFF, 0xAA, !0u64, !0u64);
        let s = PartialStateRecall::score(row, anchor, &set(&[0, 1]), &set(&[2, 3]));
        // match_d = 0, differ_d = 128, match_score = 1, differ_score = 1, product = 1.
        assert!((s - 1.0).abs() < 1e-12);
    }

    #[test]
    fn empty_match_blocks_zero() {
        let anchor = fp(0xFF, 0xAA, 0xBB, 0xCC);
        let row = fp(0, 0, 0, 0);
        let s = PartialStateRecall::score(row, anchor, &HashSet::new(), &set(&[0, 1, 2, 3]));
        assert_eq!(s, 0.0);
    }

    #[test]
    fn empty_differ_blocks_zero() {
        let anchor = fp(0xFF, 0xAA, 0xBB, 0xCC);
        let row = fp(0, 0, 0, 0);
        let s = PartialStateRecall::score(row, anchor, &set(&[0, 1, 2, 3]), &HashSet::new());
        assert_eq!(s, 0.0);
    }

    #[test]
    fn top_k_orders_descending() {
        let anchor = fp(0xFF, 0xAA, 0x00, 0x00);
        let row_a = (RowId(1), fp(0xFF, 0xAA, !0u64, !0u64)); // ideal: score 1.0
        let row_b = (RowId(2), fp(0xFF, 0xAA, 0xFF, 0xFF));   // partial differ
        let row_c = (RowId(3), fp(0x00, 0x00, !0u64, !0u64)); // perfect differ (1.0); match 0.90625 (12 of 128 match bits differ)
        let result = PartialStateRecall::top_k(
            anchor,
            &[row_a, row_b, row_c],
            &set(&[0, 1]),
            &set(&[2, 3]),
            3,
        );
        assert_eq!(result[0].0, RowId(1));
        // row_c: match_score 0.90625 × differ_score 1.0 = 0.90625, so it is second,
        // ahead of row_b (score 0.125) and behind row_a (score 1.0).
        assert!(result[0].1 > result[1].1);
    }

    #[test]
    fn top_k_with_k_zero_returns_empty() {
        let anchor = fp(0, 0, 0, 0);
        let rows = [(RowId(1), fp(0xFF, 0, 0, 0))];
        let result = PartialStateRecall::top_k(anchor, &rows, &set(&[0, 1]), &set(&[2, 3]), 0);
        assert!(result.is_empty());
    }

    #[test]
    fn top_k_with_k_one_returns_best_row() {
        let anchor = fp(0xFF, 0xAA, 0, 0);
        let rows = [(RowId(1), fp(0xFF, 0xAA, !0, !0)), (RowId(2), fp(0, 0, !0, !0))];
        let result = PartialStateRecall::top_k(anchor, &rows, &set(&[0, 1]), &set(&[2, 3]), 1);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0, RowId(1));
        assert!((result[0].1 - 1.0).abs() < 1e-12);
    }

    #[test]
    fn single_block_score() {
        let anchor = fp(0, 0, 0, 0);
        let row = fp(0, !0, 0, 0);
        let s = PartialStateRecall::score(row, anchor, &set(&[0]), &set(&[1]));
        assert!((s - 1.0).abs() < 1e-12);
    }

    #[test]
    fn top_k_respects_k() {
        let anchor = fp(0, 0, 0, 0);
        let rows: Vec<(RowId, Fingerprint256)> =
            (0u128..10).map(|i| (RowId(i), fp(i as u64, 0, !0u64, !0u64))).collect();
        let result = PartialStateRecall::top_k(
            anchor, &rows, &set(&[0, 1]), &set(&[2, 3]), 3);
        assert_eq!(result.len(), 3);
    }
}
