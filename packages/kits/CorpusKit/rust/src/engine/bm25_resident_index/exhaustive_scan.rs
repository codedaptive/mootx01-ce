use super::BM25ResidentIndex;
use crate::{BM25Parameters, SparseHit};

impl BM25ResidentIndex {
    pub fn exhaustive_scan(&self, query_terms: &[String], k: usize, parameters: BM25Parameters) -> Vec<SparseHit> {
        self.rank(query_terms, k, parameters, None, &|_| true)
    }
}
