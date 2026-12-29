import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SynapseKit
import SubstrateML

extension RandomIndexingProvider {

    // MARK: EmbeddingProvider

    /// Produce the distributional embedding for `text`.
    ///
    /// Splits text into keyword tokens, pools their context vectors through
    /// the fitted basis (`DistributionalPooling.pool`), and projects the
    /// pooled unit vector through FloatSimHash to produce the 256-bit Engram.
    ///
    /// Empty input returns Engram.zero (EmbeddingProvider contract).
    public func embed(_ text: String) async throws -> Engram {
        let v = await contextVector(for: text)
        guard !v.isEmpty else { return .zero }
        return FloatSimHash.project(vector: v, seed: projectionSeed)
    }

    /// Return the D-dimensional pooled unit vector for `text`.
    ///
    /// This is the honest semantic vector: a point in the RI space
    /// where nearby terms share context. Callers using the float lane
    /// get real distributional coordinates — never a hash-of-surface-form
    /// masquerading as a semantic embedding.
    ///
    /// Empty input returns `[]` (EmbeddingProvider.embedFloat contract).
    ///
    /// When the provider HAS a finalized basis but all query tokens are OOV,
    /// throws `SynapseKitError.embedFloatVocabMiss` so the corpus layer can
    /// surface `FloatLaneOutcome.unavailableNoVocabHit` instead of
    /// misclassifying the miss as a structural opt-out.
    public func embedFloat(_ text: String) async throws -> [Float] {
        // No finalized basis (untrained, or trained without finalize): return
        // [] so the corpus layer uses the structural opt-out path
        // (unavailableProviderOptOut) — no basis exists to pool against.
        guard isFinalized, !vocab.isEmpty else { return [] }
        // Empty or token-free input: return [] without a vocab-miss throw.
        // The corpus layer's Corpus.floatNearest guards limit==0 and empty
        // query before calling embedFloat, but callers can bypass that guard
        // by calling embedFloat directly. Empty is structurally "no query",
        // not a vocabulary miss — emit no float vector, no error.
        let terms = defaultKeywordTokens(text)
        guard !terms.isEmpty else { return [] }

        let pooled = DistributionalPooling.pool(
            terms: terms, vectors: vocab, idf: idfTable,
            meanDirection: meanDirection, dimension: dimensions)
        if pooled.hits == 0 {
            // Finalized provider, non-empty query, but all query terms OOV:
            // throw a vocab-miss error so the corpus layer maps to
            // unavailableNoVocabHit instead of the misleading providerOptOut.
            throw SynapseKitError.embedFloatVocabMiss(
                "random-indexing: vocab size \(vocab.count), but 0 of \(terms.count) query token(s) matched"
            )
        }
        // Terms matched but the pooled vector collapsed to zero (every matched
        // term weighs 0, or the text is the corpus mean itself): explicit
        // no-signal, reported as an opt-out rather than a vocabulary miss.
        return pooled.vector ?? []
    }

    /// Produce the engram AND the pooled unit vector from a SINGLE pooling
    /// computation.
    ///
    /// `embed` projects the pooled vector and `embedFloat` returns it, so a
    /// caller that needs both would otherwise run `contextVector(for:)` twice.
    /// This override computes it ONCE and returns both outputs.
    ///
    /// Byte-identical to calling `embed` then `embedFloat` separately:
    /// the engram is `FloatSimHash.project` of the vector (or `.zero` when the
    /// vector is empty), and `floats` reproduces `embedFloat`'s result with its
    /// vocab-miss throw collapsed to `[]` (the `embedPair` opt-out contract).
    /// When the basis is not finalized the pooled vector is `[]`, so the engram
    /// is `.zero` and floats are `[]` — identical to the separate calls.
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        let v = await contextVector(for: text)
        guard !v.isEmpty else { return (.zero, []) }
        return (FloatSimHash.project(vector: v, seed: projectionSeed), v)
    }

    // MARK: Private helpers

    /// Compute the pooled unit vector for `text` as a pure function of the
    /// finalized basis. Returns `[]` for an unfinalized basis, empty text,
    /// all-OOV text, or a pooled vector that collapsed to zero.
    private func contextVector(for text: String) async -> [Float] {
        guard isFinalized, !text.isEmpty else { return [] }
        // Tokenize into keyword tokens (lowercase, alpha/digit split) via the
        // single canonical CorpusKit tokenizer, shared by BM25 and every
        // distributional provider (RI/LSA).
        let terms = defaultKeywordTokens(text)
        guard !terms.isEmpty else { return [] }
        return DistributionalPooling.pool(
            terms: terms, vectors: vocab, idf: idfTable,
            meanDirection: meanDirection, dimension: dimensions).vector ?? []
    }
}
