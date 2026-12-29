// smoothedInverseDocumentFrequency.swift
//
// The one IDF weighting every distributional provider in CorpusKitProviders
// derives its weights from (counts: TermDocumentCounts.swift).

import Foundation

/// The one IDF weighting shared by every distributional provider:
///
///     idf(t) = max(0, ln((N + 1) / (df(t) + 1)))
///
/// Add-1 smoothing on both sides keeps the ratio finite for df = 0 (an
/// unseen term is informative, not undefined) and drives a term that
/// appears in every document to exactly 0 (it carries no information about
/// which document it came from). Natural log; `Float` throughout, so the
/// Swift `log` (logf) and Rust `f32::ln` produce identical bits — the LSA
/// canonical vectors pin this.
///
/// - Parameters:
///   - df: documents that contain the term at least once.
///   - N: documents in the training corpus.
public func smoothedInverseDocumentFrequency(documentFrequency df: Int, documentCount N: Int) -> Float {
    max(0, log(Float(N + 1) / Float(df + 1)))
}
