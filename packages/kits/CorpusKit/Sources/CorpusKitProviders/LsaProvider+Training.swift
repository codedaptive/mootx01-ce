import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SubstrateML
import SynapseKit

extension LsaProvider {

    // MARK: Training

    /// Add a training document to the term-document matrix.
    ///
    /// Delegates tokenization, vocabulary construction (encounter-order
    /// index assignment), TF count accumulation, and DF count accumulation
    /// to the shared `TermDocumentCounts` builder.
    ///
    /// Training is additive across multiple `train` calls (each call
    /// adds one document column to the term-document matrix).
    ///
    /// - Parameter document: Raw document text. Tokenized by
    ///   `defaultKeywordTokens` (lowercase, alpha/digit split).
    ///
    /// - Note: Does NOT call Date() — determinism invariant.
    public func train(document: String) {
        counts.addDocument(document)
    }

    // MARK: Finalization

    /// Compute TF-IDF weights, build the term-document matrix, and run SVD.
    ///
    /// Must be called after all `train` calls and before any `embed` calls.
    /// Calling `finalize()` again recomputes from the current counts (useful
    /// when `train` was called again after the first `finalize()`).
    ///
    /// ## Matrix layout
    ///
    /// The term-document matrix M is documents × terms (numDocs × vocabSize).
    /// Row i is document i; column j is term j in the vocabulary.
    /// M[i][j] = tfidf(term_j, doc_i).
    ///
    /// The SVD runs on M directly when documents ≥ vocabulary size, because
    /// JacobiSVD requires rows ≥ columns. Otherwise it runs on Mᵀ and swaps U
    /// and Vt. The rank is clamped to min(numDocs, vocabulary).
    ///
    /// ## TF-IDF formula
    ///
    ///   tf(t, d)   = log(1 + raw_count(t, d))
    ///   idf(t)     = log((N + 1) / (df(t) + 1))
    ///   tfidf(t,d) = tf(t, d) * idf(t)
    ///
    /// Natural log on both sides; add-1 smoothing in IDF denominator.
    public func finalize() {
        _ = finalize(budget: .unbounded)
    }
}
