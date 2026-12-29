// TermDocumentCounts+Accessors.swift
//
// What consumers read from `TermDocumentCounts` once every document is added.

import Foundation
import CorpusKit

extension TermDocumentCounts {

    /// Number of documents added so far.
    public var documentCount: Int { tfCounts.count }

    /// Number of documents that contain `term` at least once; 0 for a term
    /// the corpus never produced.
    public func documentFrequency(of term: String) -> Int {
        guard let idx = vocab[term] else { return 0 }
        return dfCounts[idx] ?? 0
    }

    /// The smoothed IDF weight of `term` over this corpus — see
    /// `smoothedInverseDocumentFrequency(documentFrequency:documentCount:)`.
    public func inverseDocumentFrequency(of term: String) -> Float {
        smoothedInverseDocumentFrequency(
            documentFrequency: documentFrequency(of: term), documentCount: documentCount)
    }

    /// term → document frequency for every term in the vocabulary — the
    /// shape the counts codec persists (`writeStringU32Map`).
    public var documentFrequencies: [String: Int] {
        var out: [String: Int] = [:]
        out.reserveCapacity(vocab.count)
        for (term, idx) in vocab {
            out[term] = dfCounts[idx] ?? 0
        }
        return out
    }

    /// Vocabulary cardinality.
    public var vocabularySize: Int { vocab.count }
}
