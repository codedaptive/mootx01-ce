// exhaustive_scan.rs: `InvertedIndex::exhaustive_scan` and `scoped_top_k`, the exact DAAT scans.

use std::collections::HashMap;

use super::item_ordinal::ItemOrdinal;
use super::{InvertedIndex, QUANT_SCALE};
use crate::engine::sparse_types::SparseHit;

impl InvertedIndex {
    pub fn exhaustive_scan(&self, query: &[(u32, i32)], k: usize) -> Vec<SparseHit> {
        if k == 0 || query.is_empty() {
            return Vec::new();
        }
        let mut scores: HashMap<ItemOrdinal, i64> = HashMap::new();
        for (term_id, qw) in query {
            let Some(posts) = self.sorted_postings.get(term_id) else { continue };
            for posting in posts {
                *scores.entry(posting.ordinal).or_insert(0) += i64::from(*qw) * i64::from(posting.impact);
            }
        }
        self.ranked_scores(scores, k)
    }

    pub fn scoped_top_k(
        &self,
        query: &[(u32, i32)],
        k: usize,
        is_allowed: &dyn Fn(&str) -> bool,
    ) -> Vec<SparseHit> {
        if k == 0 || query.is_empty() {
            return Vec::new();
        }
        let mut scores: HashMap<ItemOrdinal, i64> = HashMap::new();
        for (term_id, qw) in query {
            let Some(posts) = self.sorted_postings.get(term_id) else { continue };
            for posting in posts {
                // The admission predicate speaks item ids; map at the boundary.
                if !is_allowed(self.item_ids[posting.ordinal as usize].as_str()) { continue; }
                *scores.entry(posting.ordinal).or_insert(0) += i64::from(*qw) * i64::from(posting.impact);
            }
        }
        self.ranked_scores(scores, k)
    }

    fn ranked_scores(&self, scores: HashMap<ItemOrdinal, i64>, k: usize) -> Vec<SparseHit> {
        let mut sorted: Vec<(ItemOrdinal, i64)> = scores.into_iter().filter(|&(_, score)| score > 0).collect();
        sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        sorted.truncate(k);
        sorted
            .into_iter()
            .map(|(ordinal, score)| SparseHit {
                item_id: self.item_ids[ordinal as usize].clone(),
                impact: score as f32 / QUANT_SCALE as f32,
            })
            .collect()
    }
}
