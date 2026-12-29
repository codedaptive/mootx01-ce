#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// AppleNLProvider+Embedding.swift
//
// The engram and the RAW (unnormalized) float vector of `AppleNLProvider`.
//
// ## Binary engram (FloatSimHash)
//
//   `FloatSimHash.project(vector:seed:)` assigns each dimension a random
//   hyperplane direction and sets a bit based on the sign of the dot product.
//   The sign of a dot product is invariant under positive scaling of the
//   vector — L2 normalisation does not change it. Therefore the binary engram
//   from `AppleNLProvider` is IDENTICAL to the one from `NLEmbeddingProvider`
//   for the same text (same OS model, same direction, same sign). The ONLY
//   reason their engrams differ at all is the distinct projection seed, which
//   maps to a different set of random hyperplanes.
//
// ## Absent lane
//
//   On a language where `NLEmbedding.sentenceEmbedding(for:)` returns nil
//   (the OS has no model for that language), `embedFloat` returns `[]` and
//   `embed` returns `.zero` — the standard absent-lane opt-out contract.
//
#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateML
import SynapseKit

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// FloatSimHash.project: SubstrateML (projection seed isolates buckets)
// FloatVecOps.l2Normalize: SubstrateKernel — deliberately NOT called
// here; this provider preserves raw magnitudes for l2/dot metrics.
// ─────────────────────────────────────────────────────────────────

extension AppleNLProvider {

    // MARK: EmbeddingProvider

    /// Produce the 256-bit Engram for `text`.
    ///
    /// Projects the RAW (unnormalized) float vector through FloatSimHash.
    /// Returns `.zero` when the OS has no sentence-embedding model for the
    /// configured language or when `text` is empty.
    ///
    /// Note: the binary engram is direction-based (sign of dot products with
    /// random hyperplanes) and therefore invariant under positive scaling.
    /// The engram is structurally identical to what `NLEmbeddingProvider`
    /// would produce for the same text with the same OS model, EXCEPT that
    /// the projection seeds differ — this provider uses
    /// `appleNLProviderProjectionSeed` ("APNLRAW1"), so engrams key to a
    /// distinct storage partition (invariant I-4 of CORPUSKIT_SPEC).
    public func embed(_ text: String) async throws -> Engram {
        let v = rawFloatVector(for: text)
        guard !v.isEmpty else { return .zero }
        return FloatSimHash.project(vector: v, seed: projectionSeed)
    }

    /// Return the RAW (unnormalized) OS sentence-embedding float vector for `text`.
    ///
    /// This is the key distinction from `NLEmbeddingProvider.embedFloat`: this
    /// method does NOT call `FloatVecOps.l2Normalize`. The vector's magnitude
    /// reflects the underlying `NLEmbedding` model output.
    ///
    /// Returns `[]` when:
    ///   - `text` is empty (no-query signal, not an error).
    ///   - The OS has no sentence-embedding model for the configured language
    ///     — the absent-lane opt-out contract.
    ///
    /// The caller can verify non-normalisation by computing the L2 magnitude:
    ///   `sqrt(floats.reduce(0) { $0 + $1 * $1 })` will differ from 1.0 for
    ///   non-trivial text on a working OS model.
    public func embedFloat(_ text: String) async throws -> [Float] {
        rawFloatVector(for: text)
    }

    /// Produce the Engram and the RAW float vector from a SINGLE
    /// `NLEmbedding.vector(for:)` call.
    ///
    /// Avoids computing the embedding twice when a caller needs both outputs.
    /// Byte-identical to calling `embed(_:)` then `embedFloat(_:)` separately.
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        let v = rawFloatVector(for: text)
        guard !v.isEmpty else { return (.zero, []) }
        return (FloatSimHash.project(vector: v, seed: projectionSeed), v)
    }

    // MARK: Private helpers

    /// Compute the RAW (unnormalized) float vector for `text` using NLEmbedding.
    ///
    /// Returns `[]` on empty input or when the OS has no model for the
    /// configured language. This is the canonical opt-out path. The
    /// deliberate absence of `FloatVecOps.l2Normalize` is the core design
    /// decision: preserving magnitude enables l2 and dot-product metrics.
    private func rawFloatVector(for text: String) -> [Float] {
        guard !text.isEmpty else { return [] }
        // Look up the OS-bundled sentence embedding model for the configured
        // language. Returns nil when the OS has no model — graceful absent-lane
        // opt-out, not an error. The English model is broadly available on
        // macOS 12+/iOS 15+; other languages may not be.
        guard let embedding = NLEmbedding.sentenceEmbedding(for: language) else {
            return []
        }
        // NLEmbedding.vector(for:) returns nil when the text cannot be embedded.
        // Treat nil as an opt-out (same contract as NLEmbeddingProvider).
        guard let raw = embedding.vector(for: text) else {
            return []
        }
        // Cast Double → Float (NLEmbedding returns [Double]).
        // Do NOT call FloatVecOps.l2Normalize here — preserving the raw
        // magnitude is the explicit design goal of this provider. See the
        // header of `AppleNLProvider.swift` for the rationale.
        return raw.map { Float($0) }
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
