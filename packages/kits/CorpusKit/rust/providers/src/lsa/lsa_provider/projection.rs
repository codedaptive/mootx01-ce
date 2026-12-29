use corpus_kit::default_keyword_tokens;
use engram_lib::Engram;
use std::collections::HashMap;
use substrate_kernel::float_vec_ops;
use substrate_ml::float_simhash;

use super::LsaProvider;

impl LsaProvider {
    /// Return the k-dim LSA embedding for `text` via the fold-in formula.
    /// Returns `None` if finalize() not called, text is empty, or all OOV.
    pub fn embed_float(&self, text: &str) -> Option<Vec<f32>> {
        if !self.is_finalized() || text.is_empty() {
            return None;
        }
        let terms = default_keyword_tokens(text);
        if terms.is_empty() {
            return None;
        }

        // Projection keys on the REDUCED basis vocab; OOV terms
        // outside top-K contribute nothing (covered by RI).
        let vocab_size = self.basis_vocab.len();
        let k = self.effective_rank;

        // Build sparse TF-IDF query vector.
        let mut raw_counts: HashMap<usize, usize> = HashMap::new();
        let mut has_in_vocab = false;
        for term in &terms {
            if let Some(&idx) = self.basis_vocab.get(term.as_str()) {
                *raw_counts.entry(idx).or_insert(0) += 1;
                has_in_vocab = true;
            }
        }
        if !has_in_vocab {
            return None;
        }
        let mut query_tfidf = vec![0.0_f32; vocab_size];
        for (&term_idx, &count) in &raw_counts {
            let tf = (1.0 + count as f32).ln();
            let tfidf = tf * self.idf_weights[term_idx];
            query_tfidf[term_idx] = tfidf;
        }

        // Fold-in: queryVec[r] = (1 / σ_r) * dot(Vt[r], query_tfidf)
        let sigma_eps: f32 = 1e-9;
        let mut query_vec = vec![0.0_f32; k];
        let mut has_nonzero = false;
        for r in 0..k {
            let sigma = self.sigma[r];
            if sigma < sigma_eps {
                continue;
            }
            let dot: f32 = self.vt[r]
                .iter()
                .zip(query_tfidf.iter())
                .map(|(&a, &b)| a * b)
                .sum();
            query_vec[r] = dot / sigma;
            if query_vec[r] != 0.0 {
                has_nonzero = true;
            }
        }
        if !has_nonzero {
            return None;
        }

        // L2-normalise using the substrate's conformance-gated primitive.
        let normalised = float_vec_ops::l2_normalize(query_vec);
        if normalised.iter().all(|&v| v == 0.0) {
            return None;
        }
        Some(normalised)
    }

    /// Return the k-dim LSA embedding for `text` as an Engram.
    /// Returns `Engram::ZERO` if the vector cannot be computed.
    pub fn lsa_engram(&self, text: &str) -> Engram {
        match self.embed_float(text) {
            Some(v) if !v.is_empty() => float_simhash::project(&v, self.projection_seed),
            _ => Engram::ZERO,
        }
    }

    /// Return the pre-computed document embedding at `doc_idx`.
    /// Returns `None` if out of range or not finalized.
    pub fn document_embedding(&self, doc_idx: usize) -> Option<Vec<f32>> {
        if !self.is_finalized() || doc_idx >= self.counts.document_count() {
            return None;
        }
        Some(self.doc_vecs[doc_idx].clone())
    }
}
