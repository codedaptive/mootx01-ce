// TermDocumentCounts+Mutation.swift
//
// The three ways a document is folded into `TermDocumentCounts`.

import Foundation
import CorpusKit

extension TermDocumentCounts {

    /// Tokenize `text` and accumulate TF counts for one document.
    ///
    /// Terms new to the corpus are assigned the next available vocabulary
    /// index in encounter order (vocab[term] = vocab.count before insertion).
    /// Returns without recording the document if `text` tokenizes to nothing.
    ///
    /// - Parameter text: Raw document text. Tokenized by `defaultKeywordTokens`.
    ///
    /// - Note: Does NOT call Date() — determinism invariant.
    public mutating func addDocument(_ text: String) {
        let terms = defaultKeywordTokens(text)
        guard !terms.isEmpty else { return }

        // Assign vocab indices in encounter order (deterministic for a fixed
        // training sequence). New terms receive the next index atomically so
        // vocab[term] == vocab.count holds at the moment of first insertion.
        var docTF: [Int: Int] = [:]
        for term in terms {
            let idx: Int
            if let existing = vocab[term] {
                idx = existing
            } else {
                idx = vocab.count
                vocab[term] = idx
            }
            docTF[idx, default: 0] += 1
        }

        // Accumulate per-term document-frequency counts.
        // A term contributes exactly 1 to dfCounts regardless of how many
        // times it appears in this document.
        for termIdx in docTF.keys {
            dfCounts[termIdx, default: 0] += 1
        }

        tfCounts.append(docTF)
    }

    /// Fold one document into the maintained COUNTS ANCHOR only: grow the
    /// vocabulary (encounter order) and increment the document count, WITHOUT
    /// retaining the per-document TF row or accumulating document frequency.
    ///
    /// Used by the incremental-counts maintenance path. The heavy TF/DF
    /// inputs the factorization needs are re-derived by re-tokenizing the corpus
    /// at refactor, so the maintained
    /// table keeps only the lightweight growth anchor — vocabulary size and
    /// document count — current, bounding maintained state to O(vocab) rather
    /// than the O(corpus) a full `addDocument` per chunk would accumulate.
    ///
    /// Vocabulary indices are assigned in the SAME encounter order as
    /// `addDocument`, so the anchor's vocab map is deterministic and matches the
    /// Rust port byte-for-byte. An empty TF row is appended so `documentCount`
    /// reports correctly (the raw counts are intentionally not retained).
    ///
    /// - Note: Does NOT call Date() — determinism invariant.
    public mutating func addDocumentForCountsAnchor(_ text: String) {
        let terms = defaultKeywordTokens(text)
        guard !terms.isEmpty else { return }
        for term in terms where vocab[term] == nil {
            vocab[term] = vocab.count
        }
        tfCounts.append([:])
    }

    /// Fold one ALREADY-TOKENIZED document into the vocabulary and the
    /// document-frequency table, without retaining a TF row.
    ///
    /// This is the entry point for the term-consuming provider (RI),
    /// whose `train(terms:window:)` receives one document's term sequence per
    /// call. Each distinct term counts once toward `dfCounts` no matter how
    /// often it repeats in the document; a document with no terms is not
    /// recorded (same rule as `addDocument`). Vocabulary indices follow the
    /// same encounter order as `addDocument`, so the table is deterministic
    /// for a fixed document sequence on both ports.
    ///
    /// - Parameter terms: one document's lowercased keyword tokens.
    ///
    /// - Note: Does NOT call Date() — determinism invariant.
    public mutating func addDocumentTerms(_ terms: [String]) {
        guard !terms.isEmpty else { return }
        var seen: Set<Int> = []
        for term in terms {
            let idx: Int
            if let existing = vocab[term] {
                idx = existing
            } else {
                idx = vocab.count
                vocab[term] = idx
            }
            if seen.insert(idx).inserted {
                dfCounts[idx, default: 0] += 1
            }
        }
        tfCounts.append([:])
    }
}
