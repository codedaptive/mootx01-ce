use super::{BM25ResidentIndex, KeywordPostingsChange};
use std::collections::HashMap;

impl BM25ResidentIndex {
    pub fn held_footprint_after(&self, changes: &[KeywordPostingsChange]) -> u64 {
        let mut postings = self.main.posting_count + self.overlay.posting_count;
        let mut terms = self.main.postings.len() + self.overlay.postings.len();
        let mut documents = self.main.item_ids.len() + self.overlay.docs.len();
        let mut frequencies = HashMap::new();
        let mut docs = HashMap::new();
        for change in changes {
            let id = &change.item_id;
            let next = &change.term_frequencies;
            let previous = docs.insert(id, next).or_else(|| self.overlay.docs.get(id).map(|d| &d.0));
            if let Some(old) = previous.filter(|old| !old.is_empty()) {
                documents -= 1;
                postings -= old.len();
                for term in old.keys() {
                    let count = frequencies.entry(term).or_insert_with(|| self.overlay.postings[term].len());
                    *count -= 1;
                    terms -= usize::from(*count == 0);
                }
            }
            documents += usize::from(!next.is_empty());
            postings += next.len();
            for term in next.keys() {
                let count = frequencies.entry(term)
                    .or_insert_with(|| self.overlay.postings.get(term).map_or(0, HashMap::len));
                terms += usize::from(*count == 0);
                *count += 1;
            }
        }
        Self::footprint(postings as u64, terms as u64, documents as u64)
    }
}
