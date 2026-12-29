import Foundation
import ModelRuntimeKit

public actor ArcticSelectorStubBackend: ModelRuntimeBackend, ModelRuntimeBackendFactory {
    public enum Answer: Sendable { case scores, incomplete, invalid, failure, limit }
    public var answer: Answer = .scores
    public var request: ClassificationRequest?
    public init() {}
    public func set(_ answer: Answer) { self.answer = answer }
    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { self }
    public func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        self.request = request
        if case .failure = answer { throw RuntimeFailure.unavailableBackend }
        if case .limit = answer { throw RuntimeFailure.requestLimitExceeded }
        let values: [Double] = if case .invalid = answer { [1.1, 0.8, 0.4] } else { [0.7, 0.8, 0.4] }
        let scores = zip(request.labels, values).map { RuntimeScore(labelID: $0.0.id, value: $0.1) }
        let truncated: Bool = if case .incomplete = answer { true } else { false }
        return RuntimeClassification(requestID: request.requestID, scores: scores, coveredLabels: scores.count, truncated: truncated)
    }
    public func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.unsupportedPackage }
    public func cancel(requestID: UUID) async {}
    public func observedMemory(now: Date) async -> RuntimeMemorySample { .init(residentBytes: nil, workerBytes: nil, sampledAt: now) }
    public func unload() async {}
}
