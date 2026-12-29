//! Shared term-document count builder used by every distributional-semantics
//! provider in corpus-kit-providers (Random Indexing and LSA).
//!
//! ## What this module owns
//!
//!   - Tokenization via the canonical `corpus_kit::default_keyword_tokens`
//!     (for the text-consuming providers) or acceptance of an already-
//!     tokenized term sequence (for the term-consuming provider, RI).
//!   - Vocabulary construction in ENCOUNTER ORDER: terms are assigned
//!     integer indices as they are first seen across the training sequence.
//!     Deterministic for a fixed document sequence. This is a correctness
//!     invariant — the downstream SVD factorization depends on
//!     stable column indices.
//!   - Raw per-document term-frequency counts: tf_counts[docIdx][termIdx]
//!     (LSA only).
//!   - Per-term document-frequency counts: df_counts[termIdx] = number of
//!     documents that contain the term at least once. Every distributional
//!     provider derives its IDF weights from these through the ONE smoothed
//!     IDF function below.
//!
//! ## What this module does NOT own
//!
//!   - Matrix orientation (documents×terms for LSA).
//!   - Factorization (SVD for LSA).
//!   - Pooling (see distributional_pooling.rs).
//!
//! ## Cross-port contract
//!
//!   Vocab encounter order and raw counts must match the Swift port. The
//!   downstream conformance vectors pin the bit-identical result.

use std::collections::HashMap;

mod construction;
mod document_folding;
mod reads;
mod smoothed_inverse_document_frequency;

pub use smoothed_inverse_document_frequency::smoothed_inverse_document_frequency;

// MARK: - TermDocumentCounts

/// Shared term-document count builder for distributional-semantics providers.
///
/// Maintains a vocabulary (term → encounter-order index), per-document
/// raw TF counts, and per-term document-frequency counts across a sequence
/// of training documents.
///
/// After all `add_document` calls, consumers read:
///   - `vocab` — term → index map (encounter order)
///   - `tf_counts` — tf_counts[docIdx][termIdx] = raw count
///   - `df_counts` — df_counts[termIdx] = number of documents with that term
///   - `document_count()` — number of documents added
///   - `vocabulary_size()` — vocabulary cardinality
///
/// ## Encounter-order vocabulary
///
/// The first call to `add_document` that contains a new term `t` assigns
/// `vocab[t] = vocab.len()` at that moment (before insertion). This ensures
/// indices are contiguous and stable across all subsequent documents.
///
/// ## Thread safety
///
/// `TermDocumentCounts` is NOT thread-safe. All `add_document` calls must
/// complete before any consumer reads the output fields.
pub struct TermDocumentCounts {
    /// Term → vocabulary index (encounter order, deterministic for fixed sequence).
    pub vocab: HashMap<String, usize>,

    /// tf counts: tf_counts[docIdx][termIdx] = raw count in that document.
    pub tf_counts: Vec<HashMap<usize, usize>>,

    /// Document frequency: df_counts[termIdx] = number of documents containing term.
    /// LSA uses this for IDF weighting.
    pub df_counts: HashMap<usize, usize>,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests;
