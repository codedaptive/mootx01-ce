use corpus_kit::default_keyword_tokens;
use std::collections::HashMap;

use super::TermDocumentCounts;

impl TermDocumentCounts {
    /// Tokenize `text` and accumulate TF counts for one document.
    ///
    /// Terms new to the corpus are assigned the next available vocabulary
    /// index in encounter order (`vocab.len()` before insertion). Returns
    /// without recording the document if `text` tokenizes to nothing.
    ///
    /// - Note: Does not call `SystemTime::now()` — determinism invariant.
    pub fn add_document(&mut self, text: &str) {
        let terms = default_keyword_tokens(text);
        if terms.is_empty() {
            return;
        }

        // Assign vocab indices in encounter order (deterministic for a fixed
        // training sequence). New terms receive vocab.len() as their index at
        // the moment of first insertion.
        let mut doc_tf: HashMap<usize, usize> = HashMap::new();
        for term in &terms {
            let idx = if let Some(&existing) = self.vocab.get(term.as_str()) {
                existing
            } else {
                let idx = self.vocab.len();
                self.vocab.insert(term.clone(), idx);
                idx
            };
            *doc_tf.entry(idx).or_insert(0) += 1;
        }

        // Accumulate per-term document-frequency counts.
        // A term contributes exactly 1 to df_counts regardless of how many
        // times it appears in this document.
        for &term_idx in doc_tf.keys() {
            *self.df_counts.entry(term_idx).or_insert(0) += 1;
        }

        self.tf_counts.push(doc_tf);
    }

    /// Fold one document into the maintained COUNTS ANCHOR only: grow the
    /// vocabulary (encounter order) and increment the document count, WITHOUT
    /// retaining the per-document TF row or accumulating document frequency.
    ///
    /// Used by the incremental-counts maintenance path. The heavy TF/DF
    /// inputs the factorization needs are re-derived by re-tokenizing the corpus
    /// at refactor (re-tokenize-at-refactor decision), so the maintained table
    /// keeps only the lightweight growth anchor — vocabulary size and document
    /// count — current, bounding maintained state to O(vocab) rather than the
    /// O(corpus) a full `add_document` per chunk would accumulate.
    ///
    /// Vocabulary indices are assigned in the SAME encounter order as
    /// `add_document`, so the anchor's vocab map is deterministic and matches the
    /// Swift port byte-for-byte. An empty TF row is pushed so `document_count`
    /// reports correctly (the raw counts are intentionally not retained).
    ///
    /// - Note: Does not call `SystemTime::now()` — determinism invariant.
    pub fn add_document_for_counts_anchor(&mut self, text: &str) {
        let terms = default_keyword_tokens(text);
        if terms.is_empty() {
            return;
        }
        for term in &terms {
            if !self.vocab.contains_key(term.as_str()) {
                let idx = self.vocab.len();
                self.vocab.insert(term.clone(), idx);
            }
        }
        self.tf_counts.push(HashMap::new());
    }

    /// Fold one ALREADY-TOKENIZED document into the vocabulary and the
    /// document-frequency table, without retaining a TF row.
    ///
    /// Entry point for the term-consuming provider (RI), whose `train`
    /// receives one document's term sequence per call. Each distinct term
    /// counts once toward `df_counts` no matter how often it repeats; a
    /// document with no terms is not recorded (same rule as `add_document`).
    /// Vocabulary indices follow the same encounter order as `add_document`.
    ///
    /// - Note: Does not call `SystemTime::now()` — determinism invariant.
    pub fn add_document_terms(&mut self, terms: &[&str]) {
        if terms.is_empty() {
            return;
        }
        let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
        for term in terms {
            let idx = if let Some(&existing) = self.vocab.get(*term) {
                existing
            } else {
                let idx = self.vocab.len();
                self.vocab.insert((*term).to_string(), idx);
                idx
            };
            if seen.insert(idx) {
                *self.df_counts.entry(idx).or_insert(0) += 1;
            }
        }
        self.tf_counts.push(HashMap::new());
    }
}
