use super::InvertedIndexStore;
use crate::engine::KeywordCorpusCounts;
use crate::{BM25Parameters, BM25ResidentIndex, SparseHit, TermFreqTable};
use persistence_kit::{query_in_chunks, Column, StorageResult, TypedValue};
use std::collections::{HashMap, HashSet};

impl InvertedIndexStore {
    pub(super) fn sqlite_score(&self, terms: &[String], k: usize, parameters: BM25Parameters,
        allowed: &dyn Fn(&str) -> bool, counts: KeywordCorpusCounts) -> StorageResult<Vec<SparseHit>> {
        let rows = self.storage.row_store();
        let read = |table: &str, column: &str, values: HashSet<&String>| {
            let keys: Vec<_> = values.into_iter().cloned().map(TypedValue::Text).collect();
            query_in_chunks(rows.as_ref(), table, &Column::new(table, column), &keys, None)
        };
        let mut frequencies = TermFreqTable::new();
        for row in read("iix_termfreqs", "term", terms.iter().collect())? {
            if let (Some(TypedValue::Text(term)), Some(TypedValue::Text(id)), Some(TypedValue::Int(freq))) =
                (row.get("term"), row.get("item_id"), row.get("freq"))
            {
                frequencies.entry(term.clone()).or_default().insert(id.clone(), usize::try_from(*freq).unwrap_or(0));
            }
        }
        let ids = frequencies.values().flat_map(HashMap::keys).collect();
        let mut lengths = HashMap::new();
        for row in read("iix_doclens", "item_id", ids)? {
            if let (Some(TypedValue::Text(id)), Some(TypedValue::Int(length))) = (row.get("item_id"), row.get("length")) {
                lengths.insert(id.clone(), usize::try_from(*length).unwrap_or(0));
            }
        }
        let mut index = BM25ResidentIndex::new(&frequencies, &lengths);
        index.set_scoring_totals(counts);
        Ok(index.top_k_within(terms, k, parameters, allowed))
    }
}
