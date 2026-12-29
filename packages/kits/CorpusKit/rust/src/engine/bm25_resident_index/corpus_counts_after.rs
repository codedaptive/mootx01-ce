use super::{BM25ResidentIndex, KeywordPostingsChange};
use crate::engine::KeywordCorpusCounts;
use std::collections::{HashMap, HashSet};

impl BM25ResidentIndex {
    pub(crate) fn corpus_counts_after(&self, changes: &[KeywordPostingsChange]) -> KeywordCorpusCounts {
        let mut result = self.corpus_counts();
        let mut deltas = HashMap::<&str, i64>::new();
        let mut seen = HashSet::new();
        let mut replaced = HashSet::new();
        for change in changes.iter().rev().filter(|change| seen.insert(&change.item_id)) {
            let id = &change.item_id;
            if let Some((terms, length)) = self.overlay.docs.get(id) {
                result.documents -= 1;
                result.total_length -= i64::try_from(*length).unwrap_or(i64::MAX);
                for term in terms.keys() { *deltas.entry(term).or_default() -= 1; }
            } else if let Some(o) = self.main.item_ids.binary_search(id).ok().filter(|&o| self.live(o)) {
                let length = self.main.doc_lengths[o];
                if length >= 0 {
                    result.documents -= 1;
                    result.total_length -= i64::from(length);
                }
                replaced.insert(o);
            }
            if !change.term_frequencies.is_empty() {
                result.documents += 1;
                result.total_length += i64::try_from(change.length).unwrap_or(i64::MAX);
                for term in change.term_frequencies.keys() { *deltas.entry(term).or_default() += 1; }
            }
        }
        self.subtract_main(&replaced, &mut deltas);
        for (term, delta) in deltas.into_iter().filter(|(_, delta)| *delta != 0) {
            result.postings += delta;
            let before = i64::try_from(self.document_frequency(term)).unwrap_or(i64::MAX);
            result.distinct_terms += i64::from(before == 0) - i64::from(before + delta == 0);
        }
        result
    }

    fn subtract_main<'a>(&'a self, replaced: &HashSet<usize>, deltas: &mut HashMap<&'a str, i64>) {
        if replaced.is_empty() { return; }
        for (term, &id) in &self.main.term_mapping {
            for posting in &self.main.postings[id as usize] {
                if replaced.contains(&(posting.ordinal as usize)) {
                    *deltas.entry(term).or_default() -= 1;
                }
            }
        }
    }
}
