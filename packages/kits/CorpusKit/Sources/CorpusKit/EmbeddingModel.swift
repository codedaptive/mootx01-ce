// EmbeddingModel.swift
//
// The `EmbeddingModel` enum: the embedding model a Corpus selects, and its trainable-basis seam.
// The cases and the trainable-basis seam that reads the private `carriedProvider` stay
// together in one type, which is why this file passes 150 lines.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

// MARK: - EmbeddingModel

/// Selects the embedding model the Corpus actor uses internally.
///
/// The caller names a CorpusKit case; no SynapseKit type is required
/// at the call site.
///
/// `.deterministic` is the permanent, federation-grade vector provider
/// present in every version (v1.0+). It uses FNV-1a tokenization +
/// FloatSimHash projection, requires no model asset, and produces
/// byte-identical vectors cross-device and cross-port — the reproducibility
/// federation requires. It captures surface/lexical signal, not learned
/// semantic meaning.
///
/// The distributional provider cases (`.randomIndexing`, `.lsa`) are the
/// ADDITIVE on-device learned semantic lane. They capture co-occurrence
/// semantics from the estate's own content during training. The MiniLM
/// encoder lane feeds the span re-rank stage via `CorpusKitProviders`
/// without a corresponding enum case on this surface.
public enum EmbeddingModel: Sendable {

    /// Permanent, federation-grade deterministic vector provider.
    ///
    /// Uses FNV-1a tokenization + FloatSimHash projection with a fixed
    /// seed (`0xC05BD15CA15D1B00`). Produces byte-identical 32-element
    /// float vectors across calls, across Swift/Rust ports, and across
    /// devices — the reproducibility federation requires. Captures
    /// surface/lexical signal; not a learned semantic embedding.
    ///
    /// This is NOT a test stand-in or placeholder. It is the vector
    /// representation that every version of the system (v1.0 through
    /// any future version) uses for the federation-synchronized lane.
    case deterministic

    /// Random Indexing distributional-semantics provider.
    ///
    /// The caller constructs and trains a `RandomIndexingProvider` from
    /// `CorpusKitProviders`, then passes it here. The trained provider is
    /// self-contained: it requires no model asset, no host inference
    /// closure, and captures co-occurrence semantics from the estate's own
    /// content during training.
    ///
    /// Unlike the named model cases, `.randomIndexing` carries the fully-built
    /// provider rather than an inference closure, because the provider state
    /// (the trained vocabulary) is built externally by the caller before
    /// constructing the Corpus.
    ///
    /// See honest semantic fusion for the rationale and `RandomIndexingProvider`
    /// in `CorpusKitProviders` for the full training API.
    case randomIndexing(provider: any EmbeddingProvider & Sendable)

    /// LSA (Latent Semantic Analysis) distributional-semantics provider.
    ///
    /// The caller constructs and trains an `LsaProvider` (term-document matrix +
    /// deterministic Jacobi SVD truncated to k dimensions) and passes it here.
    ///
    /// See honest semantic fusion for the rationale and `LsaProvider` in
    /// `CorpusKitProviders` for the full training API.
    case lsa(provider: any EmbeddingProvider & Sendable)

#if canImport(NaturalLanguage)
    /// Apple NaturalLanguage sentence embedding provider (Swift-only).
    ///
    /// Uses `NLEmbedding.sentenceEmbedding(for:)` — the OS-bundled sentence
    /// similarity model (macOS 12+/iOS 15+). No model asset download, no
    /// model dependency. Lower quality than `NLContextualEmbeddingProvider`
    /// but immediately available on any macOS/iOS device.
    ///
    /// This is an ADDITIVE lane — it does not replace the deterministic or
    /// distributional providers. It is ITEM-LOCAL: the vector is a pure
    /// function of the input text computed once on write; no training step.
    ///
    /// When the OS has no sentence-embedding model for the configured language,
    /// this lane opts out gracefully (`embedFloat` returns `[]` → the corpus
    /// layer maps to `unavailableProviderOptOut`).
    ///
    /// Apple-only: `NaturalLanguage` is an Apple system framework, so this case
    /// exists only where that framework is available.
    case nlEmbedding(provider: any EmbeddingProvider & Sendable)

    /// Apple NaturalLanguage contextual (transformer) embedding provider (Apple-only).
    ///
    /// Uses `NLContextualEmbedding` — an on-device transformer model that
    /// produces contextual per-token representations, mean-pooled to a sentence
    /// embedding. Higher quality than `.nlEmbedding` at the cost of a
    /// downloadable language asset that may not be present on first use.
    ///
    /// When the asset is unavailable, this lane opts out gracefully (`embedFloat`
    /// returns `[]` → `unavailableProviderOptOut`). The provider NEVER blocks on
    /// a download; asset prefetch is the host app's responsibility via
    /// `NLContextualEmbedding.requestAssets(for:completionHandler:)`.
    ///
    /// This is an ADDITIVE lane — item-local, no training step, no basis.
    ///
    /// Apple-only: same framework dependency as `.nlEmbedding`.
    case nlContextualEmbedding(provider: any EmbeddingProvider & Sendable)
#endif // canImport(NaturalLanguage)

    /// Default: deterministic (no model asset required).
    public static let `default`: EmbeddingModel = .deterministic

    // MARK: - Trainable-basis seam

    /// The provider this model carries, if the case carries one.
    ///
    /// The distributional cases carry an externally-built provider;
    /// the deterministic and named-model cases carry an inference closure (or
    /// nothing) and construct their provider lazily in `makeProvider()`. This
    /// accessor is the join point for the trainable-basis seam: it returns the
    /// carried provider so `reconstruct(from:)` and `isTrainable` can probe its
    /// `TrainableEmbeddingBasis` conformance without re-running construction.
    private var carriedProvider: (any EmbeddingProvider & Sendable)? {
        switch self {
        case .randomIndexing(let p), .lsa(let p):
            return p
        // The Apple NL cases carry a provider (EmbeddingProvider & Sendable), but
        // they are stateless — no TrainableEmbeddingBasis conformance. We return the carried
        // provider here so callers that need the provider instance (e.g. direct inspection)
        // can obtain it. `isTrainable` will still be false
        // because neither NL provider conforms to TrainableEmbeddingBasis.
#if canImport(NaturalLanguage)
        case .nlEmbedding(let p), .nlContextualEmbedding(let p):
            return p
#endif
        case .deterministic:
            return nil
        }
    }

    /// Whether this model's provider can be trained on a corpus and
    /// reconstructed from a serialized basis.
    ///
    /// True only when the carried provider conforms to
    /// `TrainableEmbeddingBasis` (the RI and LSA distributional providers).
    /// The Apple NL cases carry a provider that does NOT conform, so they
    /// report `false`. The deterministic case carries no provider and reports
    /// `false`.
    ///
    /// The content engine reads this to choose how a slot's basis digest is derived.
    public var isTrainable: Bool {
        carriedProvider is TrainableEmbeddingBasis
    }

    /// Reconstruct the provider for this model from a serialized basis blob.
    ///
    /// Dispatched by the enum case, which knows whether its carried provider
    /// is a `TrainableEmbeddingBasis`. A type-erased value cannot reconstruct
    /// itself into its concrete type, so reconstruction is routed through the
    /// `TrainableEmbeddingBasis.reconstructBasis(from:)` witness on the carried
    /// provider — which IS the right concrete type and delegates to that
    /// type's `init(deserializing:)`. CorpusKit core never names the concrete
    /// provider type, so layering (providers → core) is preserved.
    ///
    /// The deterministic case and the stateless Apple NL cases
    /// have no trained basis to restore and throw `CorpusKitError.notTrainable`
    /// rather than crashing or returning a wrong provider.
    ///
    /// - Parameter basis: the serialized basis blob (from `serializeBasis()`).
    /// - Returns: a reconstructed provider, type-erased.
    /// - Throws: `CorpusKitError.notTrainable` when the model is not a
    ///   trainable-basis conformer; `CorpusKitError.decodingFailure` when the
    ///   blob is truncated, the format version is unknown, or the provider
    ///   magic does not match the carried provider's type.
    public func reconstruct(from basis: Data) throws -> any EmbeddingProvider & Sendable {
        guard let trainable = carriedProvider as? TrainableEmbeddingBasis else {
            throw CorpusKitError.notTrainable(
                "embedding model is not a trainable-basis provider; reconstruction "
                + "from a serialized basis is only supported for RI/LSA")
        }
        return try trainable.reconstructBasis(from: basis)
    }
}
