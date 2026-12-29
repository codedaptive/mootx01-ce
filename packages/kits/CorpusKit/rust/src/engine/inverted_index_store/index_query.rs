use super::InvertedIndexStore;
use crate::{Algorithm, BM25Parameters, BM25ResidentIndex, SparseHit};
use persistence_kit::{ResidencyHint, StorageResult};

impl InvertedIndexStore {
    pub fn top_k(
        &self,
        query_terms: &[String],
        k: usize,
        parameters: BM25Parameters,
        algorithm: Algorithm,
    ) -> StorageResult<Vec<SparseHit>> {
        self.try_with_index(query_terms, k, parameters, Some(algorithm), &|_| true)
    }

    pub fn top_k_within(
        &self,
        query_terms: &[String],
        k: usize,
        parameters: BM25Parameters,
        is_allowed: &dyn Fn(&str) -> bool,
    ) -> StorageResult<Vec<SparseHit>> {
        self.try_with_index(query_terms, k, parameters, None, is_allowed)
    }

    fn try_with_index(&self, terms: &[String], k: usize, parameters: BM25Parameters,
        algorithm: Option<Algorithm>, allowed: &dyn Fn(&str) -> bool) -> StorageResult<Vec<SparseHit>> {
        let query = |index: &BM25ResidentIndex| match algorithm {
            Some(a) => index.top_k(terms, k, parameters, a),
            None => index.top_k_within(terms, k, parameters, allowed),
        };
        if let Some(index) = self.lock_resident().as_ref() { return Ok(query(index)); }
        let counts = self.live_counts()?;
        if let Some(index) = self.lock_resident().as_ref() { return Ok(query(index)); }
        if self.builds_on_query()
            && self.storage.configuration().residency_hint != ResidencyHint::DiskBacked
        {
            self.cold_build()?;
            if let Some(index) = self.lock_resident().as_ref() { return Ok(query(index)); }
        }
        self.sqlite_score(terms, k, parameters, allowed, counts)
    }
}
