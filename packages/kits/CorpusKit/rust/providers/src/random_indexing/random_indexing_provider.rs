use std::collections::HashMap;

use crate::term_document_counts::TermDocumentCounts;

mod accessors;
mod basis_serialization;
mod construction;
mod counts_serialization;
mod embedding_provider;
mod restore_validation;
mod trainable_embedding_basis;
mod training;

// MARK: - RandomIndexingProvider

/// Random Indexing distributional-semantics embedding provider.
///
/// An instance holds a trained vocabulary map (term → context vector) plus
/// the pooling fit derived from it: the per-term IDF table and the unit
/// corpus-mean direction. Build the vocabulary by calling `train` once per
/// document, then `finalize` before embedding. An unfinalized provider
/// returns `Engram::ZERO` and an empty float vector for any text (no basis);
/// a finalized provider returns them for text whose every term is OOV (the
/// explicit no-context signal, surfaced as a vocabulary miss on the float lane).
///
/// Training is NOT concurrency-safe. Callers must complete all `train`
/// calls and the `finalize` before concurrent `embed`/`embed_float` calls.
///
/// ## Conformance
///
/// Conforms to `synapsekit::EmbeddingProvider`. `model_id = "random-indexing-v1"`,
/// `model_version = "1.1.0"`. Projection seed = `RI_PROJECTION_SEED`.
///
/// The distributional provider in the dense recall lane (fusion signal #2).
pub struct RandomIndexingProvider {
    model_id: String,
    model_version: String,
    /// FloatSimHash projection seed. Fixed to RI_PROJECTION_SEED; stored for
    /// cross-provider seed isolation per spec I-4.
    projection_seed: u64,
    /// Trained context vectors, keyed by lowercased term.
    /// Read-only after training is complete.
    vocab: HashMap<String, Vec<f32>>,
    /// Document frequency and document count accumulated by `train`, one
    /// document per call. Training-phase state: persisted in the counts blob
    /// (it feeds `finalize`), never in the basis blob.
    counts: TermDocumentCounts,
    /// Smoothed IDF per vocabulary term, fitted at `finalize`. Applied to
    /// documents and queries alike by `distributional_pooling::pool`.
    idf_table: HashMap<String, f32>,
    /// Unit corpus-mean direction fitted at `finalize` (D long), or empty
    /// when no term contributed. Removed from every pooled vector.
    mean_direction: Vec<f32>,
    /// True once `finalize` has fitted the pooling state for the current
    /// vocabulary; cleared by every `train` call.
    is_finalized: bool,
}
