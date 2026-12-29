//! `apriori_join`.

use crate::association_rule_mining::Item;

// MARK: - Internal helpers

/// Apriori join step: produce size-k candidates from sorted (k-1)-itemsets.
///
/// Two (k-1)-itemsets join when they share the first k-2 items
/// (the prefix condition).  Since `level` is sorted, itemsets sharing
/// a prefix are adjacent. The join scans all pairs of the level, so its cost
/// is O(n^2) in the level size.
///
/// For k=2 (from 1-itemsets): all pairs combine (prefix of length 0
/// is vacuously shared).
pub(super) fn apriori_join(level: &[Vec<Item>]) -> Vec<Vec<Item>> {
    if level.is_empty() {
        return Vec::new();
    }
    let prev_k = level[0].len();
    let prefix_len = if prev_k > 0 { prev_k - 1 } else { 0 };

    let mut candidates = Vec::new();
    for i in 0..level.len() {
        for j in (i + 1)..level.len() {
            let a = &level[i];
            let b = &level[j];

            // Shared-prefix condition.
            let shared = a[..prefix_len] == b[..prefix_len];

            if shared {
                // a and b differ only at position prev_k-1 (the last item).
                // Since level is sorted and i < j, a[prev_k-1] < b[prev_k-1].
                let mut candidate = a.clone();
                candidate.push(b[prev_k - 1]);
                candidates.push(candidate);
            }
        }
    }
    candidates
}
