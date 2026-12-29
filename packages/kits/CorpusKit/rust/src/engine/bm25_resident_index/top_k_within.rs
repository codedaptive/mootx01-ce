use super::BM25ResidentIndex;
use crate::{BM25Parameters, SparseHit};

impl BM25ResidentIndex {
    pub fn top_k_within(&self, query_terms: &[String], k: usize, parameters: BM25Parameters,
        is_allowed: &dyn Fn(&str) -> bool) -> Vec<SparseHit> {
        self.rank(query_terms, k, parameters, None, is_allowed)
    }
}
