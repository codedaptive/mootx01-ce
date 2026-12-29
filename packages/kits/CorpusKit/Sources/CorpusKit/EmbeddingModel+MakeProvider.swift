// EmbeddingModel+MakeProvider.swift
//
// EmbeddingModel to provider construction: `makeProvider()`.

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

// MARK: - EmbeddingModel → provider construction

extension EmbeddingModel {
    // Deterministic seed is CorpusKit-specific; distinct from all model seeds.
    private static let deterministicSeed: UInt64 = 0xC05B_D15C_A15D_1B00

    /// Construct the concrete EmbeddingProvider for this model selection.
    /// The returned value is held privately inside the Corpus actor (or the
    /// shared-content `CorpusContentEngine`) and never exposed on the public
    /// API. Internal — not fileprivate — so the content engine reuses the
    /// SAME provider construction (one engine, not a fork).
    func makeProvider() -> any EmbeddingProvider {
        switch self {
        case .randomIndexing(let provider):
            // The caller built and trained the provider externally. Pass it
            // through unchanged — no further construction needed here.
            return provider

        case .lsa(let provider):
            // The caller built and trained the LsaProvider externally (term-
            // document matrix + SVD). Pass through unchanged.
            return provider

        case .deterministic:
            // FNV-1a 64-bit hash of the input text drives a 32-element
            // float vector. Each element is drawn from an LCG seeded by
            // the text hash, mapped to [-1, 1]. Consistent across calls;
            // not semantically meaningful.
            return FloatSimHashEmbeddingProvider(
                modelID: "corpus-deterministic-v1",
                modelVersion: "1.0.0",
                projectionSeed: EmbeddingModel.deterministicSeed,
                inference: { text in
                    let fnvPrime: UInt64 = 1_099_511_628_211
                    let lcgMultiplier: UInt64 = 6_364_136_223_846_793_005
                    let lcgIncrement: UInt64 = 1_442_695_040_888_963_407
                    var h = text.utf8.reduce(UInt64(14_695_981_039_346_656_037)) {
                        ($0 ^ UInt64($1)) &* fnvPrime
                    }
                    return (0..<32).map { _ in
                        h = h &* lcgMultiplier &+ lcgIncrement
                        // High 24 bits as a mantissa in [0, 1), then scale to [-1, 1].
                        let mantissa = Float(h >> 40) / Float(1 << 24)
                        return mantissa * 2.0 - 1.0
                    }
                }
            )

#if canImport(NaturalLanguage)
        case .nlEmbedding(let provider):
            // The caller constructed an NLEmbeddingProvider (or a compatible
            // EmbeddingProvider) externally and passes it through here — same
            // pattern as .randomIndexing(provider:). No further construction needed.
            return provider

        case .nlContextualEmbedding(let provider):
            // Same pass-through pattern. The caller constructed an
            // NLContextualEmbeddingProvider externally; we register it
            // as the serving provider for the "apple-nlcontextual-v1" lane.
            return provider
#endif // canImport(NaturalLanguage)
        }
    }
}
