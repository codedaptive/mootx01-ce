use std::collections::HashMap;

use super::TermDocumentCounts;

impl TermDocumentCounts {
    /// Create a new, empty builder.
    pub fn new() -> Self {
        TermDocumentCounts {
            vocab: HashMap::new(),
            tf_counts: Vec::new(),
            df_counts: HashMap::new(),
        }
    }

    /// Reconstruct a count builder from a known vocabulary and document
    /// count, WITHOUT re-tokenizing any text (the deserialization path).
    ///
    /// LSA reads only `vocab` (term → index, for query fold-in) and
    /// `document_count()` (for the `document_embedding(doc_idx)` range check)
    /// from a finalized provider — the raw per-document TF counts are
    /// training-phase scratch not needed for embedding. A deserialized
    /// provider therefore seeds this builder with the persisted vocab and one
    /// empty TF row per document so `document_count()` is preserved while the
    /// (non-embed-relevant) raw counts are left empty.
    pub fn from_restored(vocab: HashMap<String, usize>, document_count: usize) -> Self {
        TermDocumentCounts {
            vocab,
            // One empty TF row per document preserves `document_count()`.
            tf_counts: vec![HashMap::new(); document_count],
            df_counts: HashMap::new(),
        }
    }

    /// Reconstruct the document-frequency table of a term-consuming provider
    /// (RI) from persisted counts: term → df, plus the document count.
    ///
    /// Terms receive indices in ascending UTF-8 byte order of the term — the
    /// order the counts codec writes them in — so the restored table is a
    /// deterministic function of the persisted map on both ports. The TF rows
    /// are placeholders (the providers never kept them).
    pub fn from_restored_document_frequencies(
        document_frequencies: HashMap<String, usize>,
        document_count: usize,
    ) -> Self {
        let mut ordered: Vec<(String, usize)> = document_frequencies.into_iter().collect();
        ordered.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let mut vocab = HashMap::with_capacity(ordered.len());
        let mut df_counts = HashMap::with_capacity(ordered.len());
        for (index, (term, df)) in ordered.into_iter().enumerate() {
            vocab.insert(term, index);
            df_counts.insert(index, df);
        }
        TermDocumentCounts {
            vocab,
            tf_counts: vec![HashMap::new(); document_count],
            df_counts,
        }
    }
}

impl Default for TermDocumentCounts {
    fn default() -> Self {
        Self::new()
    }
}
