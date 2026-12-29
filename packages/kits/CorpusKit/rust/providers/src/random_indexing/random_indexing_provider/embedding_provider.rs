use engram_lib::Engram;
use substrate_ml::float_simhash;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::distributional_pooling;

use super::RandomIndexingProvider;

impl RandomIndexingProvider {
    /// Pool `text` through the finalized basis. Returns `None` for an
    /// unfinalized basis, empty text, all-OOV text, or a pooled vector that
    /// collapsed to zero. The second element counts the distinct terms that
    /// had a context vector (0 = vocabulary miss).
    fn pooled(&self, text: &str) -> (Option<Vec<f32>>, usize) {
        if !self.is_finalized || text.is_empty() {
            return (None, 0);
        }
        // corpus_kit::default_keyword_tokens is the single keyword tokenizer shared by
        // all distributional providers (RI, LSA) and by BM25.
        let terms = corpus_kit::default_keyword_tokens(text);
        if terms.is_empty() {
            return (None, 0);
        }
        distributional_pooling::pool(
            &terms,
            &self.vocab,
            &self.idf_table,
            &self.mean_direction,
            self.dimensions(),
        )
    }

    /// Compute the pooled unit vector for `text`, or `None` when there is no
    /// signal (see `pooled`).
    fn context_vector(&self, text: &str) -> Option<Vec<f32>> {
        self.pooled(text).0
    }
}

impl EmbeddingProvider for RandomIndexingProvider {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn model_version(&self) -> &str {
        &self.model_version
    }

    /// Produce the distributional embedding for `text`.
    ///
    /// Pools the text through the fitted basis and projects the pooled unit
    /// vector through `float_simhash::project` to produce the 256-bit Engram.
    /// Empty input returns `Engram::ZERO` (EmbeddingProvider contract).
    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        match self.context_vector(text) {
            None => Ok(Engram::ZERO),
            Some(v) => Ok(float_simhash::project(&v, self.projection_seed)),
        }
    }

    /// Return the D-dimensional pooled unit vector for `text`.
    ///
    /// - No finalized basis (untrained, or trained without `finalize`):
    ///   returns `Ok(vec![])` — structural opt-out, no basis to pool against.
    /// - Empty or non-tokenisable input: returns `Ok(vec![])`.
    /// - Finalized provider, all query tokens OOV: returns
    ///   `Err(SynapseKitError::EmbedFloatVocabMiss(...))` so the corpus layer
    ///   maps to `FloatLaneOutcome::UnavailableNoVocabHit` rather than the
    ///   misleading `UnavailableProviderOptOut`.
    /// - Terms matched but the pooled vector collapsed to zero: `Ok(vec![])`
    ///   (honest no-signal, an opt-out rather than a vocabulary miss).
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        if !self.is_finalized || self.vocab.is_empty() {
            return Ok(vec![]);
        }
        if text.is_empty() {
            return Ok(vec![]);
        }
        let terms = corpus_kit::default_keyword_tokens(text);
        if terms.is_empty() {
            return Ok(vec![]);
        }
        let (vector, hits) = distributional_pooling::pool(
            &terms,
            &self.vocab,
            &self.idf_table,
            &self.mean_direction,
            self.dimensions(),
        );
        if hits == 0 {
            return Err(SynapseKitError::EmbedFloatVocabMiss(format!(
                "random-indexing: vocab size {}, but 0 of {} query token(s) matched",
                self.vocab.len(),
                terms.len()
            )));
        }
        Ok(vector.unwrap_or_default())
    }

    /// Produce the engram AND the pooled unit vector from a SINGLE pooling
    /// computation.
    ///
    /// `embed` projects the pooled vector and `embed_float` returns it, so a
    /// caller that needs both would otherwise pool twice. This override pools
    /// ONCE and returns both outputs.
    ///
    /// Byte-identical to calling `embed` then `embed_float` separately: the
    /// engram is `float_simhash::project` of the vector (or `Engram::ZERO` when
    /// there is no signal), and `floats` reproduces `embed_float`'s result with
    /// its vocab-miss error collapsed to `vec![]` (the `embed_pair` opt-out
    /// contract).
    fn embed_pair(&self, text: &str) -> Result<(Engram, Vec<f32>), SynapseKitError> {
        match self.context_vector(text) {
            None => Ok((Engram::ZERO, Vec::new())),
            Some(v) => Ok((float_simhash::project(&v, self.projection_seed), v)),
        }
    }
}
