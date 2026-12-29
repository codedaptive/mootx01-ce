use std::collections::HashMap;

use crate::distributional_pooling;
use crate::random_indexing::ri_index_vector::ri_index_vector_with_dimensions;

use super::RandomIndexingProvider;

impl RandomIndexingProvider {
    // MARK: - Training

    /// Train on one document: accumulate co-occurrence context vectors and
    /// the document-frequency table.
    ///
    /// For each term at position i in `terms`, add the index vector of
    /// each neighbour within [i−window, i+window] to the target term's
    /// context vector. Every distinct term in the call counts once toward
    /// its document frequency, and the call counts as one document (an
    /// empty call is not a document). Training is additive — multiple
    /// `train` calls extend the same vocabulary, enabling streaming updates
    /// over a growing estate. Call `finalize` after the last document.
    ///
    /// The window is symmetric: for position i, all j in
    /// `max(0, i-window)..=min(len-1, i+window)` where j ≠ i are neighbours.
    pub fn train(&mut self, terms: &[&str], window: usize) {
        let n = terms.len();
        if n == 0 {
            return;
        }
        let dimensions = self.dimensions();
        // Document frequency: one document per call, each distinct term once.
        // Terms arrive lowercased (the tokenizer lowercases), so the df keys
        // match the vocab keys.
        self.counts.add_document_terms(terms);
        self.is_finalized = false;
        // Precompute each position's index vector ONCE; each position's
        // (deterministic) index vector is needed for every neighbour pair
        // within the window, and computing it once per position keeps the
        // accumulation bit-identical to a per-pair recomputation.
        let idx_vecs: Vec<Vec<f32>> = terms.iter()
            .map(|t| ri_index_vector_with_dimensions(t, dimensions)).collect();
        // Precompute the lowercased vocab keys ONCE (lowercasing is idempotent
        // on the lowercased tokens the tokenizer emits).
        let keys: Vec<String> = terms.iter().map(|t| t.to_lowercase()).collect();
        for i in 0..n {
            // Context: every term within ±window positions, excluding self.
            let lo = i.saturating_sub(window);
            let hi = (i + window).min(n - 1);
            // No neighbours (the window collapses to {i}) → create no entry. A
            // neighbourless term stays OOV in the vector table (its document
            // frequency is still counted above).
            if hi <= lo {
                continue;
            }
            // Bind the target's context vector ONCE per position, accumulate
            // every neighbour in ascending j order — the order fixes the bits.
            let cv = self
                .vocab
                .entry(keys[i].clone())
                .or_insert_with(|| vec![0.0f32; dimensions]);
            for j in lo..=hi {
                if j == i {
                    continue;
                }
                let neighbour_index = &idx_vecs[j];
                for d in 0..dimensions {
                    cv[d] += neighbour_index[d];
                }
            }
        }
    }

    /// Fit the pooling state from the accumulated training counts: the
    /// smoothed IDF of every vocabulary term and the unit corpus-mean
    /// direction `l2_normalize(Σ_t df(t)·idf(t)·cv(t))`.
    ///
    /// A pure function of (`vocab`, document frequencies, document count),
    /// so two finalizations over identical accumulated state produce
    /// identical tables, and the counts path (restore counts → finalize)
    /// yields the same basis bytes as the corpus path. Idempotent; must be
    /// called after the last `train` and before any embed.
    pub fn finalize(&mut self) {
        let mut idf: HashMap<String, f32> = HashMap::with_capacity(self.vocab.len());
        for term in self.vocab.keys() {
            idf.insert(term.clone(), self.counts.inverse_document_frequency(term));
        }
        self.idf_table = idf;
        let counts = &self.counts;
        self.mean_direction = distributional_pooling::mean_direction(
            &self.vocab,
            &self.idf_table,
            |term| counts.document_frequency(term),
            self.dimensions(),
        );
        self.is_finalized = true;
    }
}
