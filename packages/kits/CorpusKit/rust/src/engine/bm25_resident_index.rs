mod apply;
mod corpus_counts;
mod corpus_counts_after;
mod footprint;
mod held_footprint;
mod projected_footprint;
mod keyword_postings_change;
mod main_part;
mod main_part_build;
mod main_part_top_k;
mod overlay;
mod rank;
mod rebuild_bound;
mod rebuild_bound_floor;
mod top_k;
mod top_k_within;
mod exhaustive_scan;

use crate::TermFreqTable;
use std::collections::HashMap;
pub use keyword_postings_change::KeywordPostingsChange;
use main_part::BM25MainPart;
use overlay::BM25Overlay;

pub struct BM25ResidentIndex {
    main: BM25MainPart,
    tombstones: Vec<u64>,
    overlay: BM25Overlay,
    posting_count: usize,
    distinct_term_count: usize,
    num_docs: usize,
    total_length: usize,
    doc_freq_delta: HashMap<String, isize>,
}

impl BM25ResidentIndex {
    pub fn new(term_freqs: &TermFreqTable, doc_lengths: &HashMap<String, usize>) -> Self {
        let main = BM25MainPart::build(term_freqs, doc_lengths);
        Self {
            posting_count: main.posting_count,
            distinct_term_count: main.postings.iter().filter(|list| !list.is_empty()).count(),
            num_docs: main.num_docs,
            total_length: main.total_length,
            tombstones: vec![0; main.item_ids.len().div_ceil(64)],
            main,
            overlay: BM25Overlay::default(),
            doc_freq_delta: HashMap::new(),
        }
    }

    pub(crate) fn set_scoring_totals(&mut self, counts: crate::engine::KeywordCorpusCounts) {
        self.num_docs = usize::try_from(counts.documents).unwrap_or(0);
        self.total_length = usize::try_from(counts.total_length).unwrap_or(0);
    }

    fn live(&self, ordinal: usize) -> bool {
        self.tombstones[ordinal / 64] & (1u64 << (ordinal % 64)) == 0
    }

    pub fn document_count(&self) -> usize { self.num_docs }

    pub fn total_length(&self) -> usize { self.total_length }

    pub fn document_frequency(&self, term: &str) -> usize {
        let base = self.main.term_mapping.get(term)
            .map_or(0, |&id| self.main.postings[id as usize].len());
        base.saturating_add_signed(self.doc_freq_delta.get(term).copied().unwrap_or(0))
    }

    #[cfg(any(test, feature = "test-seams"))]
    pub fn overlay_document_count(&self) -> usize { self.overlay.docs.len() }

    #[cfg(any(test, feature = "test-seams"))]
    pub fn tombstone_count(&self) -> usize { self.masked_documents() }

    fn masked_documents(&self) -> usize {
        self.tombstones.iter().map(|word| word.count_ones() as usize).sum()
    }
}
