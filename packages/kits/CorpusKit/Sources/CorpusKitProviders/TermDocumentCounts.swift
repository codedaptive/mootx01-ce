// TermDocumentCounts.swift
//
// Shared term-document count builder used by every distributional-semantics
// provider in CorpusKitProviders (Random Indexing and LSA).
//
// ## What this type owns
//
//   - Tokenization via the canonical `defaultKeywordTokens` function (for
//     the text-consuming providers) or acceptance of an already-tokenized
//     term sequence (for the term-consuming provider, RI).
//   - Vocabulary construction in ENCOUNTER ORDER: terms are assigned
//     integer indices as they are first seen across the training sequence.
//     The order is deterministic for a fixed document sequence. This
//     property is a correctness invariant — the downstream SVD
//     factorization depends on stable column indices.
//   - Raw per-document term-frequency counts: tfCounts[docIdx][termIdx]
//     (LSA only).
//   - Per-term document-frequency counts: dfCounts[termIdx] = number of
//     documents that contain the term at least once. Every distributional
//     provider derives its IDF weights from these through the ONE smoothed
//     IDF function (smoothedInverseDocumentFrequency.swift).
//
// ## What this type does NOT own
//
//   - Matrix orientation (documents×terms for LSA).
//   - Factorization (SVD for LSA).
//   - Pooling (see DistributionalPooling.swift).
//
// ## Cross-port parity
//
//   The two ports must agree on vocab encounter order and raw counts.
//   Downstream conformance vectors pin the bit-identical contract.

import Foundation
import CorpusKit

// MARK: - TermDocumentCounts

/// Shared term-document count builder for distributional-semantics providers.
///
/// Maintains a vocabulary (term → encounter-order index), per-document
/// raw TF counts, and per-term document-frequency counts across a sequence
/// of training documents.
///
/// After all `addDocument` calls, consumers read:
///   - `vocab` — term → index map (encounter order)
///   - `tfCounts` — tfCounts[docIdx][termIdx] = raw count
///   - `dfCounts` — dfCounts[termIdx] = number of documents with that term
///   - `documentCount` — number of documents added
///   - `vocabularySize` — vocabulary cardinality
///
/// ## Encounter-order vocabulary
///
/// The first call to `addDocument` that contains a new term `t` assigns
/// `vocab[t] = vocab.count` at that moment (before insertion). This ensures
/// indices are contiguous and stable across all subsequent documents.
///
/// ## Thread safety
///
/// `TermDocumentCounts` is NOT thread-safe. All `addDocument` calls must
/// complete before any consumer reads the output fields.
public struct TermDocumentCounts {

    // MARK: - Storage

    /// Term → vocabulary index (encounter order, deterministic for fixed sequence).
    public internal(set) var vocab: [String: Int]

    /// tf counts: tfCounts[docIdx][termIdx] = raw count in that document.
    public internal(set) var tfCounts: [[Int: Int]]

    /// Document frequency: dfCounts[termIdx] = number of documents containing term.
    /// LSA uses this for IDF weighting.
    public internal(set) var dfCounts: [Int: Int]

    // MARK: - Initialiser

    public init() {
        self.vocab = [:]
        self.tfCounts = []
        self.dfCounts = [:]
    }

    /// Reconstruct a count builder from a known vocabulary and document
    /// count, WITHOUT re-tokenizing any text (the deserialization path).
    ///
    /// LSA reads only `vocab` (term → index, for query fold-in) and
    /// `documentCount` (for the `documentEmbedding(at:)` range check) from a
    /// finalized provider — the raw per-document TF counts are training-phase
    /// scratch not needed for embedding. A deserialized provider therefore
    /// seeds this builder with the persisted vocab and a placeholder TF row
    /// per document (empty rows: `documentCount` is preserved, but the raw
    /// counts are not — they are not part of the embed-relevant basis).
    ///
    /// - Parameters:
    ///   - vocab: term → encounter-order index, as captured at serialize time.
    ///   - documentCount: number of training documents (drives `documentCount`).
    public init(restoredVocab vocab: [String: Int], documentCount: Int) {
        self.vocab = vocab
        // One empty TF row per document so `documentCount` reports correctly.
        // The raw TF values are intentionally not restored (not embed-relevant).
        self.tfCounts = Array(repeating: [:], count: max(0, documentCount))
        self.dfCounts = [:]
    }

    /// Reconstruct the document-frequency table of a term-consuming provider
    /// (RI) from persisted counts: term → df, plus the document count.
    ///
    /// Terms receive indices in ascending UTF-8 byte order of the term — the
    /// order the counts codec writes them in — so the restored table is a
    /// deterministic function of the persisted map on both ports. The TF rows
    /// are placeholders (the providers never kept them). Document frequency is
    /// what the IDF fit reads back.
    ///
    /// - Parameters:
    ///   - documentFrequencies: term → number of documents containing it.
    ///   - documentCount: number of training documents.
    public init(restoredDocumentFrequencies documentFrequencies: [String: Int], documentCount: Int) {
        var vocab: [String: Int] = [:]
        var dfCounts: [Int: Int] = [:]
        vocab.reserveCapacity(documentFrequencies.count)
        dfCounts.reserveCapacity(documentFrequencies.count)
        let orderedTerms = documentFrequencies.keys.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
        for (index, term) in orderedTerms.enumerated() {
            vocab[term] = index
            dfCounts[index] = documentFrequencies[term]
        }
        self.vocab = vocab
        self.dfCounts = dfCounts
        self.tfCounts = Array(repeating: [:], count: max(0, documentCount))
    }
}
