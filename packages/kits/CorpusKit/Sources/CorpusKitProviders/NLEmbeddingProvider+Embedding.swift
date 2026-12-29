#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// NLEmbeddingProvider+Embedding.swift
//
// The engram and the L2-normalised sentence-embedding float vector of
// `NLEmbeddingProvider`.

#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateKernel
import SubstrateML
import SynapseKit

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// FloatSimHash.project: SubstrateML (projection seed isolates buckets)
// FloatVecOps.l2Normalize: SubstrateKernel (canonical scalar impl)
// ─────────────────────────────────────────────────────────────────

extension NLEmbeddingProvider {

    // MARK: EmbeddingProvider

    /// Produce the 256-bit Engram for `text`.
    ///
    /// Embeds via `NLEmbedding.sentenceEmbedding`, projects the resulting
    /// float vector through FloatSimHash. Returns `.zero` when the OS has no
    /// sentence-embedding model for the configured language or when `text` is empty.
    public func embed(_ text: String) async throws -> Engram {
        let v = floatVector(for: text)
        guard !v.isEmpty else { return .zero }
        return FloatSimHash.project(vector: v, seed: projectionSeed)
    }

    /// Return the OS sentence-embedding float vector for `text`.
    ///
    /// Returns `[]` when:
    ///   - `text` is empty (no-query signal, not an error).
    ///   - The OS has no sentence-embedding model for the configured language
    ///     (`NLEmbedding.sentenceEmbedding(for:)` returns nil) — the absent-lane
    ///     opt-out contract; the corpus layer degrades gracefully.
    ///
    /// On success, the vector is L2-normalised via `FloatVecOps.l2Normalize`
    /// (the canonical substrate primitive) before being returned.
    public func embedFloat(_ text: String) async throws -> [Float] {
        floatVector(for: text)
    }

    /// Produce the Engram and the L2-normalised float vector from a SINGLE
    /// `NLEmbedding.vector(for:)` call.
    ///
    /// Avoids computing the embedding twice when a caller needs both outputs.
    /// Byte-identical to calling `embed(_:)` then `embedFloat(_:)` separately.
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        let v = floatVector(for: text)
        guard !v.isEmpty else { return (.zero, []) }
        return (FloatSimHash.project(vector: v, seed: projectionSeed), v)
    }

    // MARK: Private helpers

    /// Compute the L2-normalised float vector for `text` using NLEmbedding.
    ///
    /// Returns `[]` on empty input or when the OS has no model for the
    /// configured language. This is the canonical opt-out path: the corpus
    /// layer maps `[]` to `FloatLaneOutcome.unavailableProviderOptOut`.
    private func floatVector(for text: String) -> [Float] {
        guard !text.isEmpty else { return [] }
        // Look up the OS-bundled sentence embedding model for the configured
        // language. Returns nil when the OS has no model — that is the graceful
        // degradation path (absent lane), not an error. The English model is
        // broadly available on macOS 12+/iOS 15+; other languages may not be.
        guard let embedding = NLEmbedding.sentenceEmbedding(for: language) else {
            return []
        }
        // NLEmbedding.vector(for:) returns nil when the text cannot be embedded
        // (e.g., the token falls outside the model's vocabulary or the text is
        // whitespace-only after normalization). Treat nil as an opt-out.
        guard let raw = embedding.vector(for: text) else {
            return []
        }
        // Cast Double → Float (NLEmbedding returns [Double]) then L2-normalise
        // via the canonical substrate scalar implementation. L2 normalisation
        // ensures the float lane's cosine similarity computation is on a unit
        // sphere — the same invariant every other provider enforces.
        let floats = raw.map { Float($0) }
        return FloatVecOps.l2Normalize(floats)
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
