import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SynapseKit
import SubstrateML

// MARK: - TrainableEmbeddingBasis

extension RandomIndexingProvider: TrainableEmbeddingBasis {

    /// Train the RI basis on a corpus of raw document texts.
    ///
    /// RI's training API consumes a term sequence per document, so each text
    /// is tokenized with the canonical `defaultKeywordTokens` — the SAME
    /// tokenizer `embedFloat` uses — and fed to `train(terms:window:)` at the
    /// canonical `riWindow`; `finalize()` then fits the pooling state. This
    /// reproduces the exact state of `train(terms:)` + `finalize()` driven
    /// directly from token arrays, so a basis serialized after `trainOnCorpus`
    /// is byte-identical to the fixture whose corpus is the same texts tokenized.
    public func trainOnCorpus(texts: [String]) {
        for text in texts {
            train(terms: defaultKeywordTokens(text), window: riWindow)
        }
        finalize()
    }

    /// Streamed-training page: the same per-text accumulation
    /// `trainOnCorpus` runs, finalization deferred to `finalizeTraining`.
    public func accumulateTraining(texts: [String]) {
        for text in texts {
            train(terms: defaultKeywordTokens(text), window: riWindow)
        }
    }

    public func finalizeTraining() {
        finalize()
    }

    /// Reconstruct a fresh `RandomIndexingProvider` from a serialized basis,
    /// type-erased. Delegates to `init(deserializing:)`.
    public func reconstructBasis(from basis: Data) throws -> any EmbeddingProvider & Sendable {
        let restored = try RandomIndexingProvider(deserializing: basis)
        try validateRestoredIdentity(modelID: restored.modelID, modelVersion: restored.modelVersion,
                                     seed: restored.projectionSeed)
        return restored
    }

    /// Release the in-memory vocab dictionary (~1GB on a 50K estate) and the
    /// pooling fit. The next embed call must go through reconstructBasis
    /// from BasisStore.
    public func releaseBasis() {
        vocab.removeAll(keepingCapacity: false)
        idfTable.removeAll(keepingCapacity: false)
        meanDirection.removeAll(keepingCapacity: false)
        isFinalized = false
    }
}
