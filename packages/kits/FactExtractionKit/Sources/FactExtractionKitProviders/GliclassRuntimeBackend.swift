import FactExtractionKit
import Foundation
import ModelRuntimeKit

public actor GliclassRuntimeBackend: ModelRuntimeBackend {
    public static let maximumTextBytes = 131_072
    private let encoder: GliclassPromptEncoder
    private let shape: GliclassRuntimeShape
    private let textFeatures: Bool
    private var scorer: (any GliclassWindowScorer)?
    public init(encoder: GliclassPromptEncoder, shape: GliclassRuntimeShape, textFeatures: Bool, scorer: any GliclassWindowScorer) {
        self.encoder = encoder; self.shape = shape; self.textFeatures = textFeatures; self.scorer = scorer
    }
    public func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        guard !request.labels.isEmpty else { throw RuntimeFailure.resourceDenied }
        guard request.labels.count <= shape.labelCapacity, request.limit > 0,
              request.labels.count <= request.limit else { throw RuntimeFailure.requestLimitExceeded }
        guard request.text.utf8.count <= Self.maximumTextBytes else { throw RuntimeFailure.requestLimitExceeded }
        let markers = encoder.tokens.reservedMarkers
        guard GliclassPrompt.reservedMarker(in: request.text, among: markers) == nil,
              request.labels.allSatisfy({ GliclassPrompt.reservedMarker(in: $0.text, among: markers) == nil }) else {
            throw RuntimeFailure.reservedMarker
        }
        let ids = encoder.ids(labels: request.labels.map(\.text), text: request.text)
        let mask = [true] + Array(repeating: false, count: ids.count - 2) + [true]
        let windows = try GliclassPrompt.windows(ids: ids, specialMask: mask, limit: shape.sequenceLength,
                                                 separator: encoder.tokens.separator)
        guard let scorer else { throw RuntimeFailure.unavailableBackend }
        var pooled = [Double](repeating: 0, count: request.labels.count)
        for (index, ids) in windows.enumerated() {
            try Task.checkCancellation()
            let window = try GliclassPrompt.window(ids, labelCount: request.labels.count, tokens: encoder.tokens,
                                                   textFeatures: textFeatures)
            let logits = try await scorer.logits(for: window)
            guard logits.count == request.labels.count, logits.allSatisfy(\.isFinite) else { throw RuntimeFailure.inferenceFailed }
            for label in pooled.indices {
                let probability = 1 / (1 + exp(-Double(logits[label]) / shape.temperature))
                pooled[label] = index == 0 ? probability : max(pooled[label], probability)
            }
        }
        let scores = zip(request.labels, pooled).map { RuntimeScore(labelID: $0.id, value: $1) }
        return RuntimeClassification(requestID: request.requestID, scores: scores,
            coveredLabels: scores.count, truncated: false)
    }
    public func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.unsupportedPackage
    }
    public func cancel(requestID: UUID) async {}
    public func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    public func unload() async { await scorer?.unload(); scorer = nil }
}
