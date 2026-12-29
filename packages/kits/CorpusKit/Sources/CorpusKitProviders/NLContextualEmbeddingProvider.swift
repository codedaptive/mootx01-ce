#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift). Kept for devices that cannot host a
// Core AI encoder.
// NLContextualEmbeddingProvider.swift
//
// Apple NaturalLanguage contextual (transformer) embedding provider.
//
// Uses `NLContextualEmbedding` — the on-device transformer model
// available on macOS 13+/iOS 16+. This model is MORE expensive than
// `NLEmbedding` (higher quality, larger asset) but requires a
// downloadable language asset that may not be present on first use.
//
// ## Design
//
//   item-local: the vector is a pure function of the input text,
//   computed once on write. No trainable basis, no counts, no shadow
//   swap machinery — same category as NLEmbeddingProvider.
//
//   asset availability: `NLContextualEmbedding` requires a language
//   asset that is downloaded on first use. The asset may be absent:
//   - when the device has never loaded it, or
//   - when the OS version doesn't support the requested language.
//   This provider treats an absent/unavailable asset as an ABSENT LANE
//   (embedFloat returns [], embed returns .zero) — never a crash or a
//   thrown error. The corpus layer degrades gracefully onto other lanes.
//   The decision to NOT download the asset proactively is deliberate:
//   a provider should never trigger a network fetch as a side effect of
//   an embed call. Asset management is the host app's responsibility.
//
//   float lane: NLContextualEmbedding produces per-token contextual
//   vectors. We mean-pool the per-token float arrays to obtain a single
//   sentence-level embedding and L2-normalise via the substrate primitive.
//   Mean pooling is the conventional strategy for transformer contextual
//   embeddings and is appropriate here because the model is not fine-tuned
//   for a specific pooling strategy.
//
//   binary engram: FloatSimHash.project(vector:seed:) of the pooled
//   float vector — the same pattern every other provider uses.
//
// ## Apple-only
//
//   Same as NLEmbeddingProvider: gated `#if canImport(NaturalLanguage)`.
//
// Model ID  = "apple-nlcontextual-v1"
// Version   = "1.0.0"

#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateKernel
import SubstrateML
import SynapseKit

/// Apple NaturalLanguage contextual (transformer) embedding provider.
///
/// Uses `NLContextualEmbedding` — an on-device transformer model that
/// produces contextual per-token representations and then mean-pools them
/// to a sentence-level embedding. Higher quality than `NLEmbeddingProvider`
/// at the cost of a larger per-language downloadable asset.
///
/// ## Asset availability
///
/// `NLContextualEmbedding` may not be immediately available: the language
/// asset must be downloaded and the OS must support the language. This
/// provider NEVER blocks on a download and NEVER throws when the asset is
/// absent. Instead it returns `[]` / `.zero` — the standard absent-lane
/// opt-out that the corpus layer maps to `unavailableProviderOptOut`. The
/// host app can trigger asset prefetch via
/// `NLContextualEmbedding.requestAssets(for:completionHandler:)` before
/// constructing this provider; this provider does not do so itself.
///
/// ## Pooling
///
/// `NLContextualEmbedding.embeddingResult(for:language:)` returns per-token
/// float vectors. We mean-pool all token vectors to produce a single
/// sentence-level float array and L2-normalise via `FloatVecOps.l2Normalize`
/// (the canonical substrate primitive). Mean pooling is the conventional
/// choice for a transformer without a dedicated sentence-pooling head.
///
/// ## Thread safety
///
/// `NLContextualEmbeddingProvider` is `Sendable`. All stored fields are
/// constant after initialisation; all async work is side-effect-free
/// (no state mutation).
///
/// ## Sanctioned divergence
///
/// Swift-only (`#if canImport(NaturalLanguage)`). The package minimum
/// deployment target is macOS 26 / iOS 26, above the NLContextualEmbedding
/// API floor (macOS 13 / iOS 16), so no @available guard is needed beyond
/// the `#if canImport(NaturalLanguage)` gate.
public struct NLContextualEmbeddingProvider: EmbeddingProvider, Sendable {

    // MARK: EmbeddingProvider required properties

    public let modelID: String
    public let modelVersion: String

    // MARK: Internal

    /// FloatSimHash projection seed. Fixed to nlContextualEmbeddingProjectionSeed;
    /// stored as an instance field so tests can verify seed isolation.
    let projectionSeed: UInt64

    /// The NaturalLanguage language tag for the contextual embedding asset.
    /// Defaults to English. When the OS has no asset for this language,
    /// embedFloat returns [] (graceful absent-lane opt-out).
    let language: NLLanguage

    // MARK: Initialiser

    /// Create an `NLContextualEmbeddingProvider` for the given language.
    ///
    /// - Parameters:
    ///   - modelID: Storage key. Default: `"apple-nlcontextual-v1"`.
    ///   - modelVersion: Version string. Default: `"1.0.0"`.
    ///   - language: The language tag for the contextual embedding model.
    ///     Default: `.english`. When the asset for this language is absent
    ///     or unavailable, the provider opts out (returns `[]`) gracefully.
    ///   - projectionSeed: FloatSimHash seed. Defaults to
    ///     `nlContextualEmbeddingProjectionSeed` ("APNLCTX1"). Only override
    ///     in tests that verify seed isolation.
    public init(
        modelID: String = "apple-nlcontextual-v1",
        modelVersion: String = "1.0.0",
        language: NLLanguage = .english,
        projectionSeed: UInt64 = nlContextualEmbeddingProjectionSeed
    ) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.language = language
        self.projectionSeed = projectionSeed
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
