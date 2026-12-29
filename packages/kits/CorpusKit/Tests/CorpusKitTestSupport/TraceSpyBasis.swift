import Foundation
import CorpusKit
import EngramLib
import SynapseKit

/// A trainable provider that records each text it trains on and embeds. Two of them, with
/// distinct model ids, are the two held slots. The corpus-path `trainOnCorpus` is the call traced.
public final class TraceSpyBasis: EmbeddingProvider, TrainableEmbeddingBasis, @unchecked Sendable {
    public let modelID: String
    public let modelVersion: String = "1.0.0"
    private let trace: TrainingTrace

    public init(modelID: String, trace: TrainingTrace) {
        self.modelID = modelID
        self.trace = trace
    }

    public func embed(_ text: String) async throws -> Engram {
        trace.record(TrainingCall(modelID: modelID, kind: "embed", texts: [text]))
        return Engram.zero
    }

    public func trainOnCorpus(texts: [String]) {
        trace.record(TrainingCall(modelID: modelID, kind: "train", texts: texts))
    }

    public func trainOnCorpus(texts: [String], budget: RetrainingBudget) -> RetrainingOutcome {
        trace.record(TrainingCall(modelID: modelID, kind: "train", texts: texts))
        return .completed
    }

    public func accumulateTraining(texts: [String]) {
        trace.record(TrainingCall(modelID: modelID, kind: "accumulate", texts: texts))
    }

    public func finalizeTraining() {
        trace.record(TrainingCall(modelID: modelID, kind: "finalize", texts: []))
    }

    public func serializeBasis() -> Data { Data() }

    public func releaseBasis() {}

    // The counts path is never taken: `finalizeFromCounts()` keeps its default `false`, so the
    // retrain runs the corpus path that `trainOnCorpus` records.
    public func addToCounts(text: String) {}

    public func serializeCounts() -> Data { Data() }

    public var countsVocabularySize: Int { 0 }

    public func restoreCounts(from data: Data) throws {}

    public func reconstructBasis(from basis: Data) throws -> any EmbeddingProvider & Sendable { self }
}
