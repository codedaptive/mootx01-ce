import Foundation
import ModelRuntimeKit

/// Lattice classification over a window scorer. Refusals are the ones the
/// `lattice-lib-providers` crate is to match: label count or limit out of range
/// and text over 128 KiB are `resourceDenied`; a reserved marker is
/// `reservedMarker`. Each window's logit becomes `sigmoid(logit / temperature)`
/// and each label keeps its maximum over windows. Deadlines are the manager's;
/// task cancellation is checked per window.
public actor LatticeClassifierBackend: ModelRuntimeBackend {
    /// UTF-8 bytes of source text accepted per request.
    public static let maximumTextBytes = 131_072
    private let encoder: LatticePromptEncoder
    private let shape: LatticeClassifierShape
    private var scorer: (any LatticeWindowScorer)?
    public init(encoder: LatticePromptEncoder, shape: LatticeClassifierShape, scorer: any LatticeWindowScorer) {
        self.encoder = encoder; self.shape = shape; self.scorer = scorer
    }
    public func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        guard !request.labels.isEmpty, request.labels.count <= shape.labelCapacity, request.limit > 0,
              request.labels.count <= request.limit else { throw RuntimeFailure.resourceDenied }
        guard request.text.utf8.count <= Self.maximumTextBytes else { throw RuntimeFailure.resourceDenied }
        guard LatticePrompt.reservedMarker(in: request.text) == nil,
              request.labels.allSatisfy({ LatticePrompt.reservedMarker(in: $0.text) == nil }) else {
            throw RuntimeFailure.reservedMarker
        }
        let ids = encoder.ids(labels: request.labels.map(\.text), text: request.text)
        // The encoder adds exactly one leading and one trailing special id.
        let mask = [true] + Array(repeating: false, count: ids.count - 2) + [true]
        let windows = try LatticePrompt.windows(ids: ids, specialMask: mask, limit: shape.sequenceLength)
        // Checked after the request is validated and windowed.
        guard let scorer else { throw RuntimeFailure.unavailableBackend }
        var pooled = [Double](repeating: 0, count: request.labels.count)
        for (index, ids) in windows.enumerated() {
            try Task.checkCancellation()
            let logits = try await scorer.logits(for: try LatticePrompt.window(ids, labelCount: request.labels.count))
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
