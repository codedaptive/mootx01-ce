import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SubstrateML
import SynapseKit

extension LsaProvider {

    // MARK: EmbeddingProvider

    /// Return the k-dimensional LSA embedding for `text`.
    ///
    /// Uses the "fold-in" formula for query texts not in the training corpus:
    ///   queryVec[r] = (1 / σ_r) * dot(Vt[r], tfidfQuery)
    /// Then L2-normalised and projected through FloatSimHash.
    ///
    /// Returns Engram.zero if the SVD is not ready (finalize() not called)
    /// or all query terms are OOV.
    public func embed(_ text: String) async throws -> Engram {
        guard let v = lsaVector(for: text), !v.isEmpty else { return .zero }
        return FloatSimHash.project(vector: v, seed: projectionSeed)
    }

    /// Return the k-dimensional L2-normalised LSA float vector for `text`.
    ///
    /// Returns `[]` when finalize() has not been called (no basis) or when
    /// the projection produces an all-zero result (e.g. all-zero SVD from a
    /// 1-doc corpus — a basis quality issue, not a vocabulary miss).
    ///
    /// Throws `SynapseKitError.embedFloatVocabMiss` when the provider HAS a
    /// finalized basis and non-empty vocabulary, but all query tokens are
    /// OOV — distinguishing a vocabulary coverage gap from a structural
    /// opt-out so `Corpus.floatNearest` maps to the correct dark-lane reason.
    public func embedFloat(_ text: String) async throws -> [Float] {
        // No finalized basis: return [] (structural no-basis → providerOptOut
        // is the correct dark-lane signal, not vocabMiss).
        guard svd != nil, !basisVocab.isEmpty else { return [] }
        // Empty or non-tokenisable input: return [] (emptyQuery guard fires
        // in Corpus.floatNearest before this path is reached in practice).
        guard !text.isEmpty else { return [] }
        let terms = defaultKeywordTokens(text)
        guard !terms.isEmpty else { return [] }
        // Check OOV before computing the full LSA projection.
        // When the reduced vocab is non-empty but the query hits none of it,
        // throw embedFloatVocabMiss so the corpus layer surfaces the reason.
        let hasInVocab = terms.contains { basisVocab[$0] != nil }
        guard hasInVocab else {
            throw SynapseKitError.embedFloatVocabMiss(
                "lsa: reduced vocab size \(basisVocab.count), but 0 of \(terms.count) query token(s) matched"
            )
        }
        // Projection may still return nil (e.g. all singular values near zero,
        // meaning the basis is degenerate). That is a basis quality issue, not
        // a vocabulary miss — return [] to signal providerOptOut.
        return lsaVector(for: text) ?? []
    }

    /// Single-pass override: computes the LSA fold-in vector once and returns
    /// both the projected Engram and the float vector, so `embed(_:)` and
    /// `embedFloat(_:)` do not each run the fold-in. `lsaVector(for:)` is
    /// deterministic; a non-nil vector v projects to the same Engram and is
    /// returned as the float lane; a nil result (no basis, empty/non-tokenisable
    /// input, all-OOV, or a degenerate all-zero fold-in) yields `(.zero, [])`.
    /// The all-OOV `embedFloatVocabMiss` throw is not reached on this path.
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        guard let v = lsaVector(for: text), !v.isEmpty else { return (.zero, []) }
        return (FloatSimHash.project(vector: v, seed: projectionSeed), v)
    }
}
