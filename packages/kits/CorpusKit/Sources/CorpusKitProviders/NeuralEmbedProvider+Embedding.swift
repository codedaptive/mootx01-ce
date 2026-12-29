#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift).
// NeuralEmbedProvider+Embedding.swift
//
// The engram and the RAW (unnormalized) mean-pooled word-vector embedding of
// `NeuralEmbedProvider`. The pooling shape: the header of
// `NeuralEmbedProvider.swift`.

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
// FloatVecOps.l2Normalize: deliberately NOT called — raw magnitudes
// are preserved for l2/dot metrics (same contract as AppleNLProvider).
// ─────────────────────────────────────────────────────────────────

extension NeuralEmbedProvider {

    // MARK: EmbeddingProvider

    /// Produce the 256-bit Engram for `text`.
    ///
    /// Projects the RAW (unnormalized) mean-pooled float vector through
    /// FloatSimHash. Returns `.zero` when the OS has no word-embedding
    /// model for the configured language, when no token has a vector, or
    /// when `text` is empty (cross-provider empty-string contract).
    public func embed(_ text: String) async throws -> Engram {
        let v = rawFloatVector(for: text)
        guard !v.isEmpty else { return .zero }
        return FloatSimHash.project(vector: v, seed: projectionSeed)
    }

    /// Return the RAW (unnormalized) mean-pooled word-vector embedding for
    /// `text`.
    ///
    /// Dimension equals the OS word-embedding model's dimension for the
    /// configured language (`NLEmbedding.wordEmbedding(for:)?.dimension`).
    ///
    /// Returns `[]` when:
    ///   - `text` is empty (no-query signal, not an error).
    ///   - The OS has no word-embedding model for the configured language.
    ///   - No token of `text` is covered by the OS lexicon.
    /// All three are the absent-lane opt-out contract, not errors.
    public func embedFloat(_ text: String) async throws -> [Float] {
        rawFloatVector(for: text)
    }

    /// Produce the Engram and the RAW float vector from a SINGLE pooling
    /// pass. Byte-identical to calling `embed(_:)` then `embedFloat(_:)`.
    public func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        let v = rawFloatVector(for: text)
        guard !v.isEmpty else { return (.zero, []) }
        return (FloatSimHash.project(vector: v, seed: projectionSeed), v)
    }

    // MARK: Private helpers

    /// Tokenize with NLTagger, look up each word token's NLEmbedding
    /// vector, and mean-pool the covered tokens. UNNORMALIZED by design.
    ///
    /// The divisor is the count of tokens that HAVE a vector, so uncovered
    /// tokens dilute nothing.
    private func rawFloatVector(for text: String) -> [Float] {
        guard !text.isEmpty else { return [] }
        // Word-level OS embedding model. nil when the OS carries no model
        // for the language — graceful absent-lane opt-out, not an error.
        guard let embedding = NLEmbedding.wordEmbedding(for: language) else {
            return []
        }
        let dimension = embedding.dimension

        // NLTagger with the .tokenType scheme enumerates word units. The
        // tagger is created per call: NLTagger is not Sendable and this
        // provider must stay stateless.
        let tagger = NLTagger(tagSchemes: [.tokenType])
        tagger.string = text

        // Mean-pool accumulator over covered tokens. Double accumulation
        // avoids Float summation drift on long texts; the final divide
        // casts back to Float once per dimension.
        var sum = [Double](repeating: 0, count: dimension)
        var covered = 0
        tagger.enumerateTags(
            in: text.startIndex..<text.endIndex,
            unit: .word,
            scheme: .tokenType,
            options: [.omitWhitespace, .omitPunctuation]
        ) { _, range in
            // NLEmbedding lexicon lookup is case-sensitive toward lowercase
            // entries; lowercasing maximizes coverage deterministically.
            let token = String(text[range]).lowercased()
            if let vector = embedding.vector(for: token) {
                for i in 0..<dimension {
                    sum[i] += vector[i]
                }
                covered += 1
            }
            return true
        }

        // No covered token → absent-lane opt-out (same contract as an
        // absent OS model). A zero vector would poison the FloatSimHash
        // projection with a fixed all-sign pattern; [] keeps the lane dark.
        guard covered > 0 else { return [] }
        let divisor = Double(covered)
        return sum.map { Float($0 / divisor) }
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
