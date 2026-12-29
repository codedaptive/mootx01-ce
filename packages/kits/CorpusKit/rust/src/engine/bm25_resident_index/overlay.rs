use super::KeywordPostingsChange;
use crate::{BM25Parameters, BM25Weighting, TermFreqTable, QUANT_SCALE};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct BM25Overlay {
    pub(super) docs: HashMap<String, (HashMap<String, usize>, usize)>,
    pub(super) postings: TermFreqTable,
    pub(super) posting_count: usize,
}

impl BM25Overlay {
    pub(super) fn remove(&mut self, id: &str) {
        let Some((terms, _)) = self.docs.remove(id) else { return };
        self.posting_count -= terms.len();
        for term in terms.keys() {
            if let Some(list) = self.postings.get_mut(term) {
                list.remove(id);
                if list.is_empty() { self.postings.remove(term); }
            }
        }
    }

    pub(super) fn insert(&mut self, change: &KeywordPostingsChange) {
        self.posting_count += change.term_frequencies.len();
        for (term, &tf) in &change.term_frequencies {
            self.postings.entry(term.clone()).or_default().insert(change.item_id.clone(), tf);
        }
        self.docs.insert(change.item_id.clone(), (change.term_frequencies.clone(), change.length));
    }

    pub(super) fn scan(&self, terms: &[(&str, f64)], avgdl: f64, p: BM25Parameters,
        allowed: &dyn Fn(&str) -> bool) -> HashMap<&str, i64> {
        let mut scores = HashMap::new();
        for &(term, idf) in terms {
            let Some(list) = self.postings.get(term) else { continue };
            for (id, &tf) in list {
                if !allowed(id) { continue; }
                let impact = BM25Weighting::impact(
                    u32::try_from(tf).unwrap_or(u32::MAX),
                    u32::try_from(self.docs[id].1).unwrap_or(u32::MAX), idf, avgdl, p,
                );
                *scores.entry(id.as_str()).or_default() += i64::from(impact) * i64::from(QUANT_SCALE);
            }
        }
        scores
    }
}
