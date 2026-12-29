import CorpusKit
import PersistenceKit

/// A Corpus with the two held slots, a randomIndexing slot and an lsa slot, both traced.
public func twoSlotCorpus(_ storage: any Storage, trace: TrainingTrace) async throws -> Corpus {
    try await Corpus(storage: storage, models: [
        .randomIndexing(provider: TraceSpyBasis(modelID: "trace-ri-v1", trace: trace)),
        .lsa(provider: TraceSpyBasis(modelID: "trace-lsa-v1", trace: trace))
    ])
}
