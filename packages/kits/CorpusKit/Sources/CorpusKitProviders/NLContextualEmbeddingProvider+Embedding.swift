#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// NLContextualEmbeddingProvider+Embedding.swift
//
// The engram and the mean-pooled, L2-normalised contextual float vector of
// `NLContextualEmbeddingProvider`.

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

extension NLContextualEmbeddingProvider {

    // MARK: EmbeddingProvider

    /// Produce the 256-bit Engram for `text`.
    ///
    /// Mean-pools the contextual token vectors, projects through FloatSimHash.
    /// Returns `.zero` when the asset is unavailable or `text` is empty.
    public func embed(_ text: String) async throws -> Engram {
        let v = await contextualVector(for: text)
        guard !v.isEmpty else { return .zero }
        return FloatSimHash.project(vector: v, seed: projectionSeed)
    }

    /// Return the mean-pooled contextual float vector for `text`.
    ///
    /// Returns `[]` when:
    ///   - `text` is empty.
    ///   - The contextual embedding asset is not available (never downloaded,
    ///     OS lacks support, or the embedding call fails for any other reason).
    ///
    /// All failure modes are collapsed to `[]` so the corpus layer applies
    /// the absent-lane opt-out path (`unavailableProviderOptOut`) rather than
    /// surfacing an error. This is intentional: asset absence is an expected
    /// operational state, not a bug.
    public func embedFloat(_ text: String) async throws -> [Float] {
        await contextualVector(for: text)
    }

    /// Produce the Engram and the mean-pooled float vector from a SINGLE
    /// `NLContextualEmbedding` call.
    ///
    /// Avoids running the embedding twice when a caller needs both outputs.
    /// Byte-identical to calling `embed(_:)` then `embedFloat(_:)` separately.
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        let v = await contextualVector(for: text)
        guard !v.isEmpty else { return (.zero, []) }
        return (FloatSimHash.project(vector: v, seed: projectionSeed), v)
    }

    // MARK: Private helpers

    /// Compute the mean-pooled, L2-normalised contextual vector for `text`.
    ///
    /// Mean pooling: sum all per-token vectors element-wise, divide by token count.
    /// Then L2-normalise via `FloatVecOps.l2Normalize` (the canonical substrate
    /// scalar implementation). Returns `[]` on any failure (empty input,
    /// unavailable asset, embedding call failure, zero-dimension result).
    private func contextualVector(for text: String) async -> [Float] {
        guard !text.isEmpty else { return [] }

        // Look up the contextual embedding model for the configured language.
        // Returns nil when the OS has no support for the language — graceful
        // absent-lane opt-out.
        guard let contextual = NLContextualEmbedding(language: language) else {
            return []
        }

        // Verify the embedding asset is available WITHOUT triggering a download.
        // hasAvailableAssets is synchronous and free — it does not initiate a
        // network request. We never download proactively from inside embed calls;
        // asset management is the host app's responsibility.
        guard contextual.hasAvailableAssets else {
            return []
        }

        // Run the contextual embedding. This is the expensive path (transformer
        // inference). Failures (model errors, unexpected dimension) return nil.
        guard let result = try? contextual.embeddingResult(for: text, language: language) else {
            return []
        }

        // Collect per-token vectors via the token-enumeration closure.
        // `NLContextualEmbeddingResult.enumerateTokenVectors` visits every token
        // in order and yields its float vector. We accumulate them for mean pooling.
        var tokenVectors: [[Float]] = []
        result.enumerateTokenVectors(in: text.startIndex..<text.endIndex) { vector, _ in
            // Cast [Double] → [Float] (NLContextualEmbedding uses Double).
            tokenVectors.append(vector.map { Float($0) })
            return true // continue enumeration
        }

        guard !tokenVectors.isEmpty else { return [] }

        let dim = tokenVectors[0].count
        guard dim > 0 else { return [] }

        // Mean pool: sum element-wise then divide by the number of tokens.
        // This is plain Swift floating-point on primitives; no substrate
        // primitive covers the sum. The L2 normalisation below is the
        // conformance-gated substrate primitive.
        var sum = [Float](repeating: 0, count: dim)
        for tokenVec in tokenVectors {
            // Guard consistent dimension across tokens (should always hold for
            // a given model version, but defensive check prevents an OOB write).
            guard tokenVec.count == dim else { continue }
            for d in 0..<dim {
                sum[d] += tokenVec[d]
            }
        }
        let count = Float(tokenVectors.count)
        let mean = sum.map { $0 / count }

        // L2-normalise via the canonical substrate scalar implementation.
        // FloatVecOps.l2Normalize is conformance-gated against the Rust port;
        // using it here guarantees output identical to any other provider that
        // normalises the same input float array.
        return FloatVecOps.l2Normalize(mean)
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
