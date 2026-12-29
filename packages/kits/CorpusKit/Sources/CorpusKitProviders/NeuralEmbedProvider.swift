#if APPLE_ENCODERS
// Apple encoder provider, compiled only when the AppleEncoders trait is on
// (off by default; see Package.swift). Kept for devices that cannot host a
// Core AI encoder.
// NeuralEmbedProvider.swift
//
// Engine-neutral neural embedding provider.
//
// Both ports answer to the SAME engine-neutral provider id
// ("neural-embed-v1") on the provision surface; the inference machinery
// underneath is an invisible per-port backend detail:
//
//     Rust  → the maintainer embedding tool (token embeddings,
//             attention-masked mean pooling; standalone tool crate,
//             subprocess protocol)
//     Swift → this provider, `NeuralEmbedProvider+Embedding.swift` (NLTagger
//             word tokenization + NLEmbedding word vectors, mean pooling;
//             Apple NaturalLanguage framework, in-process)
//
// ## Shape: NLTagger tokens → NLEmbedding word vectors → mean pool
//
//   The provider mean-pools per-token embeddings with Apple's frameworks:
//   `NLTagger` (.tokenType scheme) enumerates word tokens;
//   `NLEmbedding.wordEmbedding(for:)` supplies a per-word vector; the
//   provider mean-pools the vectors of every token the OS lexicon covers.
//   Tokens without a vector (numbers, rare words, punctuation runs)
//   contribute nothing, and the divisor is the count of covered tokens.
//
// ## UNNORMALIZED
//
//   Like AppleNLProvider, the
//   output preserves raw magnitude — no L2 normalization — so l2/dot
//   metrics stay geometrically meaningful. FloatSimHash scale-invariance
//   partitions binary engrams regardless.
//
// ## Selection policy — OFF by default
//
//   This provider is NEVER part of the default ensemble. It joins the
//   ensemble only when an estate's `embedding_provider` manifest key is
//   provisioned to "neural-embed-v1" (see
//   `EstateLifecycle.applyProvisionedEmbeddingProvider`), the same
//   opt-in path as "apple-nl-v1". The benchmark default embedding path
//   (deterministic distributional providers) is untouched.
//
// ## Determinism / absent lane
//
//   Deterministic within a given OS + model version (NLEmbedding word
//   vectors are fixed OS assets). When the OS has no word-embedding
//   model for the configured language, or no token has a vector,
//   `embedFloat` returns `[]` and `embed` returns `.zero` — the
//   standard absent-lane opt-out contract.
//
// Model ID  = "neural-embed-v1"
// Version   = "1.0.0"
//
// The two backends produce different vector spaces (different models and
// dimensions); the shared id names the neutral surface, and vectors are
// never compared across ports (they are per-estate, per-port artifacts
// tagged by modelVersion).

#if canImport(NaturalLanguage)
import NaturalLanguage
import Foundation
import CorpusKit
import EngramLib
import SubstrateML
import SynapseKit

/// Engine-neutral neural embedding provider: NLTagger word tokens
/// mean-pooled over NLEmbedding word vectors, UNNORMALIZED output.
///
/// Both ports resolve the provider id `"neural-embed-v1"` on the provision
/// surface.
/// See the file header for the token-pooling shape, the OFF-by-default selection
/// policy, and the absent-lane contract.
///
/// `NeuralEmbedProvider` is `Sendable`: all methods are stateless; the
/// only stored state is constants (`NLTagger`/`NLEmbedding` instances
/// are created per call, never stored).
public struct NeuralEmbedProvider: EmbeddingProvider, Sendable {

    // MARK: EmbeddingProvider required properties

    public let modelID: String
    public let modelVersion: String

    // MARK: Internal

    /// FloatSimHash projection seed. Fixed to neuralEmbedProjectionSeed;
    /// stored as an instance field so tests can verify seed isolation.
    let projectionSeed: UInt64

    /// The NaturalLanguage language tag the OS word-embedding model is
    /// looked up under.
    let language: NLLanguage

    // MARK: Initialiser

    /// Create a `NeuralEmbedProvider` for the given language.
    ///
    /// - Parameters:
    ///   - modelID: Storage key for this provider. Default: `"neural-embed-v1"`
    ///     — the engine-neutral id shared with the Rust port.
    ///   - modelVersion: Version string stored with every vector for
    ///     invalidation. Default: `"1.0.0"`.
    ///   - language: Language tag for `NLEmbedding.wordEmbedding(for:)`.
    ///     Default: `.english`. When the OS has no word-embedding model for
    ///     the language, `embedFloat` opts out (returns `[]`).
    ///   - projectionSeed: FloatSimHash seed. Defaults to
    ///     `neuralEmbedProjectionSeed` ("NEUEMBD1"). Only override in tests
    ///     that verify seed isolation.
    public init(
        modelID: String = "neural-embed-v1",
        modelVersion: String = "1.0.0",
        language: NLLanguage = .english,
        projectionSeed: UInt64 = neuralEmbedProjectionSeed
    ) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.language = language
        self.projectionSeed = projectionSeed
    }
}
#endif // canImport(NaturalLanguage)

#endif // APPLE_ENCODERS
