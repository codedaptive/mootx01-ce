use super::{BM25ResidentIndex, KeywordPostingsChange};
use std::collections::HashSet;

impl BM25ResidentIndex {
    pub fn apply(&mut self, change: &KeywordPostingsChange) -> bool {
        let id = &change.item_id;
        let prior: HashSet<_> = change.prior_terms.iter().flatten().collect();
        if let Some((terms, length)) = self.overlay.docs.get(id) {
            if prior.len() != terms.len() || !terms.keys().all(|term| prior.contains(term)) {
                return false;
            }
            self.num_docs -= 1;
            self.total_length -= length;
            self.overlay.remove(id);
        } else if let Some(o) = self.main.item_ids.binary_search(id).ok().filter(|&o| self.live(o)) {
            if change.prior_terms.is_none() || !self.matches_main(o, &prior) {
                return false;
            }
            self.tombstones[o / 64] |= 1u64 << (o % 64);
            if let Ok(length) = usize::try_from(self.main.doc_lengths[o]) {
                self.num_docs -= 1;
                self.total_length -= length;
            }
        } else if change.prior_terms.as_deref() != Some(&[]) {
            return false;
        }
        self.posting_count = self.posting_count - prior.len() + change.term_frequencies.len();
        for term in prior {
            self.distinct_term_count -= usize::from(self.document_frequency(term) == 1);
            *self.doc_freq_delta.entry(term.clone()).or_default() -= 1;
        }
        if !change.term_frequencies.is_empty() {
            self.overlay.insert(change);
            self.num_docs += 1;
            self.total_length += change.length;
            for term in change.term_frequencies.keys() {
                self.distinct_term_count += usize::from(self.document_frequency(term) == 0);
                *self.doc_freq_delta.entry(term.clone()).or_default() += 1;
            }
        }
        true
    }

    fn matches_main(&self, ordinal: usize, prior: &HashSet<&String>) -> bool {
        prior.len() == self.main.term_counts[ordinal] && prior.iter().all(|term| {
            self.main.term_mapping.get(*term).is_some_and(|&id| {
                self.main.postings[id as usize].binary_search_by_key(&ordinal, |p| p.ordinal as usize).is_ok()
            })
        })
    }
}
