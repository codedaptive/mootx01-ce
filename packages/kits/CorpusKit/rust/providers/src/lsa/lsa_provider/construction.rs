use std::collections::HashMap;

use crate::lsa::{LSA_DEFAULT_RANK, LSA_PROJECTION_SEED};
use crate::reduced_vocab::DEFAULT_REDUCED_VOCAB_CAP;
use crate::term_document_counts::TermDocumentCounts;

use super::LsaProvider;

impl LsaProvider {
    /// Create a new LsaProvider.
    ///
    /// - `rank`: Target LSA rank k (default 64).
    /// - `svd_sweeps`: Jacobi SVD sweep count (default 30; pinned for
    ///   cross-port conformance — do not change without updating both ports
    ///   and regenerating canonical vectors).
    pub fn new(rank: usize, svd_sweeps: usize, projection_seed: u64) -> Self {
        Self::with_parameters("lsa-v1", "1.1.0", rank, svd_sweeps, projection_seed)
    }

    /// Build with explicit model identity. Fixture tests pin the 1.0 envelope through this.
    pub fn with_parameters(
        model_id: impl Into<String>,
        model_version: impl Into<String>,
        rank: usize,
        svd_sweeps: usize,
        projection_seed: u64,
    ) -> Self {
        LsaProvider {
            model_id: model_id.into(),
            model_version: model_version.into(),
            rank: rank.max(1),
            svd_sweeps,
            projection_seed,
            counts: TermDocumentCounts::new(),
            idf_weights: Vec::new(),
            u: Vec::new(),
            vt: Vec::new(),
            sigma: Vec::new(),
            doc_vecs: Vec::new(),
            effective_rank: 0,
            reduced_vocab_cap: DEFAULT_REDUCED_VOCAB_CAP,
            basis_vocab: HashMap::new(),
        }
    }

    /// Scoped builders admit the complete vocabulary under their matrix budget.
    /// The estate provider keeps its reduced-vocabulary policy.
    pub fn with_vocabulary_limit(mut self, maximum_terms: usize) -> Self {
        self.reduced_vocab_cap = maximum_terms.max(1);
        self
    }

    pub fn basis_vocabulary_size(&self) -> usize { self.basis_vocab.len() }

    /// Create with default rank (64) and projection seed.
    pub fn default_new() -> Self {
        Self::new(LSA_DEFAULT_RANK, 30, LSA_PROJECTION_SEED)
    }

    // MARK: Training

    /// Add one training document.
    ///
    /// Delegates tokenization, vocabulary construction (encounter-order
    /// index assignment), TF count accumulation, and DF count accumulation
    /// to the shared `TermDocumentCounts` builder.
    pub fn train(&mut self, document: &str) {
        self.counts.add_document(document);
    }
}
