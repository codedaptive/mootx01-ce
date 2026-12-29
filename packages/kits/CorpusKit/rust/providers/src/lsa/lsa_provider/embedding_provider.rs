use corpus_kit::default_keyword_tokens;
use engram_lib::Engram;
use substrate_ml::float_simhash;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use super::LsaProvider;

impl EmbeddingProvider for LsaProvider {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn model_version(&self) -> &str {
        &self.model_version
    }

    /// Produce the LSA embedding for `text`.
    ///
    /// Returns `Engram::ZERO` if finalize() was not called, text is empty,
    /// or all tokens are OOV.
    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        Ok(self.lsa_engram(text))
    }

    /// Return the k-dimensional L2-normalised LSA float vector for `text`.
    ///
    /// - Not finalized / no basis: returns `Ok(vec![])` — structural opt-out.
    /// - Empty or non-tokenisable input: returns `Ok(vec![])`.
    /// - Trained basis, all query tokens OOV: returns
    ///   `Err(SynapseKitError::EmbedFloatVocabMiss(...))` so the corpus layer
    ///   maps to `FloatLaneOutcome::UnavailableNoVocabHit`.
    /// - Degenerate SVD (all-zero result): returns `Ok(vec![])` — basis quality
    ///   issue, not a vocabulary miss.
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        // No finalized basis or empty input: structural opt-out.
        if !self.is_finalized() || self.basis_vocab.is_empty() {
            return Ok(vec![]);
        }
        if text.is_empty() {
            return Ok(vec![]);
        }
        let terms = default_keyword_tokens(text);
        if terms.is_empty() {
            return Ok(vec![]);
        }
        // OOV check before full projection: throw vocabMiss when the basis is
        // trained but query hits nothing in the reduced vocab.
        let has_in_vocab = terms.iter().any(|t| self.basis_vocab.contains_key(t.as_str()));
        if !has_in_vocab {
            return Err(SynapseKitError::EmbedFloatVocabMiss(format!(
                "lsa: reduced vocab size {}, but 0 of {} query token(s) matched",
                self.basis_vocab.len(),
                terms.len()
            )));
        }
        // Degenerate SVD or all-zero fold-in: return [] (basis quality issue,
        // not OOV — the corpus layer maps this to UnavailableProviderOptOut).
        Ok(LsaProvider::embed_float(self, text).unwrap_or_default())
    }

    /// Single-pass override: compute the LSA fold-in vector ONCE (via the
    /// inherent `embed_float`) and return both the projected Engram and the float
    /// vector, deduping the double pass that `embed` + `embed_float` would
    /// otherwise run. The inherent `embed_float` is deterministic, so the outputs
    /// are byte-identical to calling the two trait methods separately: a non-empty
    /// vector v projects to the same Engram and is returned as the float lane; a
    /// `None`/empty result (no basis, empty/non-tokenisable input, all-OOV, or a
    /// degenerate all-zero fold-in) yields `(Engram::ZERO, vec![])` — matching
    /// `embed`'s `ZERO` and `embed_float`'s `vec![]` (its all-OOV `EmbedFloatVocabMiss`
    /// is swallowed to `vec![]` by the default `embed_pair`'s `unwrap_or_default`).
    fn embed_pair(&self, text: &str) -> Result<(Engram, Vec<f32>), SynapseKitError> {
        match LsaProvider::embed_float(self, text) {
            Some(v) if !v.is_empty() => {
                Ok((float_simhash::project(&v, self.projection_seed), v))
            }
            _ => Ok((Engram::ZERO, Vec::new())),
        }
    }
}
