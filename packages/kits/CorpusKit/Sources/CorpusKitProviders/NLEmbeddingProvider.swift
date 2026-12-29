#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift). Kept for devices that cannot host a
// Core AI encoder.
// NLEmbeddingProvider.swift
//
// Apple NaturalLanguage sentence embedding provider.
//
// Uses `NLEmbedding.sentenceEmbedding(for:)` — the system-bundled
// Apple sentence similarity model; guarded by `#if canImport(NaturalLanguage)`.
// No model asset download required: the embedding model ships with the
// OS. This makes it the "cheap, immediate" Apple-native comparative
// surface (vs. the Core AI bring-your-own-model path in the named
// EmbeddingModel cases).
//
// ## Design
//
//   item-local: the vector is a pure function of the input text,
//   computed once on write. No trainable basis, no counts, no shadow
//   swap machinery. Stateless, compute-once-on-write provider in the
//   opt-in Apple embedding provider family.
//
//   float lane: NLEmbedding.vector(for:) returns [Double] with the
//   underlying sentence-embedding dimension. We cast to [Float] and
//   L2-normalise via the substrate primitive so the lane is live and
//   honest: real semantic coordinates, not a hash.
//
//   binary engram: FloatSimHash.project(vector:seed:) of the pooled
//   float vector — the same pattern every other provider uses.
//
// ## Apple-only
//
//   NaturalLanguage is an Apple system framework. It is gated
//   `#if canImport(NaturalLanguage)` and confined to the Apple layer, the
//   same pattern as the `.nlTagger` novel-token fallback in LocusKit's
//   word-class tagger. The NL lanes are present or absent per platform,
//   and recall fusion handles absent lanes.
//
// Model ID  = "apple-nlembedding-v1"
// Version   = "1.0.0"

#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateKernel
import SubstrateML
import SynapseKit

/// Apple NaturalLanguage sentence embedding provider.
///
/// Uses the OS-bundled `NLEmbedding.sentenceEmbedding(for:)` model.
/// No external model asset, no training step, no model dependency:
/// the model ships with macOS 15+/iOS 18+ and is available immediately.
///
/// This is an item-local, stateless provider — the same text always
/// produces the same vector given the same OS model version. It does not
/// conform to `TrainableEmbeddingBasis` (there is no counts table or
/// retrain path). The binary engram lane is `FloatSimHash.project` of
/// the float vector; the float lane is live.
///
/// ## Graceful degradation
///
/// On a language where `NLEmbedding.sentenceEmbedding(for:)` returns nil
/// (the OS has no model for that language), `embedFloat` returns `[]` and
/// `embed` returns `.zero` — the standard absent-lane opt-out contract,
/// not an error.
///
/// ## Thread safety
///
/// `NLEmbeddingProvider` is `Sendable`. All methods are stateless; the
/// only stored state is the constant language tag and projection seed.
///
/// ## Sanctioned divergence
///
/// This provider is Swift-only (`#if canImport(NaturalLanguage)`). Parity is
/// carried by the deterministic providers.
///
/// The package minimum deployment target is macOS 26 / iOS 26, which is
/// above the NLEmbedding API floor (macOS 12 / iOS 15), so no @available
/// guard is needed here beyond the `#if canImport(NaturalLanguage)` gate.
public struct NLEmbeddingProvider: EmbeddingProvider, Sendable {

    // MARK: EmbeddingProvider required properties

    public let modelID: String
    public let modelVersion: String

    // MARK: Internal

    /// FloatSimHash projection seed. Fixed to nlEmbeddingProjectionSeed;
    /// stored as an instance field so test code can verify seed isolation.
    let projectionSeed: UInt64

    /// The NaturalLanguage language tag to look up an embedding model for.
    /// Defaults to English; callers may supply a different tag when they
    /// know the estate's primary language.
    let language: NLLanguage

    // MARK: Initialiser

    /// Create an `NLEmbeddingProvider` for the given language.
    ///
    /// - Parameters:
    ///   - modelID: Storage key for this provider. Default: `"apple-nlembedding-v1"`.
    ///   - modelVersion: Version string stored with every vector for invalidation.
    ///     Default: `"1.0.0"`.
    ///   - language: The NaturalLanguage language tag the OS embedding model is
    ///     looked up under. Default: `.english`. On estates with non-English
    ///     content, pass the appropriate tag; when the OS has no model for the
    ///     language, `embedFloat` opts out (returns `[]`) rather than crashing.
    ///   - projectionSeed: FloatSimHash seed. Defaults to `nlEmbeddingProjectionSeed`
    ///     ("APNLEMB1"). Only override in tests that verify seed isolation.
    public init(
        modelID: String = "apple-nlembedding-v1",
        modelVersion: String = "1.0.0",
        language: NLLanguage = .english,
        projectionSeed: UInt64 = nlEmbeddingProjectionSeed
    ) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.language = language
        self.projectionSeed = projectionSeed
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
