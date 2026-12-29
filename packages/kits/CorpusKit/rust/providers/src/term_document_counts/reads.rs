use std::collections::HashMap;

use super::{smoothed_inverse_document_frequency, TermDocumentCounts};

impl TermDocumentCounts {
    /// Number of documents added so far.
    pub fn document_count(&self) -> usize {
        self.tf_counts.len()
    }

    /// Number of documents that contain `term` at least once; 0 for a term
    /// the corpus never produced.
    pub fn document_frequency(&self, term: &str) -> usize {
        match self.vocab.get(term) {
            Some(idx) => *self.df_counts.get(idx).unwrap_or(&0),
            None => 0,
        }
    }

    /// The smoothed IDF weight of `term` over this corpus — see
    /// `smoothed_inverse_document_frequency`.
    pub fn inverse_document_frequency(&self, term: &str) -> f32 {
        smoothed_inverse_document_frequency(self.document_frequency(term), self.document_count())
    }

    /// term → document frequency for every term in the vocabulary — the
    /// shape the counts codec persists (`write_string_u32_map`).
    pub fn document_frequencies(&self) -> HashMap<String, usize> {
        self.vocab
            .iter()
            .map(|(term, idx)| (term.clone(), *self.df_counts.get(idx).unwrap_or(&0)))
            .collect()
    }

    /// Vocabulary cardinality.
    pub fn vocabulary_size(&self) -> usize {
        self.vocab.len()
    }
}
