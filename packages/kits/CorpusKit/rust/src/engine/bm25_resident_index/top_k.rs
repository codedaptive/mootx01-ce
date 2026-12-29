use super::BM25ResidentIndex;
use crate::{Algorithm, BM25Parameters, SparseHit};

impl BM25ResidentIndex {
    pub fn top_k(&self, query_terms: &[String], k: usize, parameters: BM25Parameters,
        algorithm: Algorithm) -> Vec<SparseHit> {
        self.rank(query_terms, k, parameters, Some(algorithm), &|_| true)
    }
}
