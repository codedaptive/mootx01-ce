import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The runtime backend over one loaded judge. `classify` decodes the payload
/// and answers the judge's confidence as the `true` label's score; a judge
/// error is the backend's error, which the manager reports as
/// `inferenceFailed`. `unload` drops the judge and its models.
public actor FactJudgeRuntimeBackend: ModelRuntimeBackend {
    private var judge: (any FactJudge)?

    public init(judge: any FactJudge) { self.judge = judge }

    public func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        guard let judge else { throw RuntimeFailure.unavailableBackend }
        guard request.taskRecipe == FactJudgeRuntime.taskRecipe, request.labels == [FactJudgeRuntime.trueLabel],
              let payload = try? JSONDecoder().decode(FactJudgeRuntime.Payload.self, from: Data(request.text.utf8)) else {
            throw RuntimeFailure.inferenceFailed
        }
        // The backend hosts an on-device judge: its verdict is a confidence. The
        // request carries no source, and nothing the backend runs leaves the device.
        let verdict = try await judge.judge(FactJudgeCandidate(template: payload.template, variant: payload.variant,
                                                               fields: payload.fields), spanText: payload.spanText,
                                            source: .localOnly)
        guard case .local(let value) = verdict else { throw RuntimeFailure.inferenceFailed }
        return RuntimeClassification(requestID: request.requestID,
            scores: [RuntimeScore(labelID: FactJudgeRuntime.trueLabel.id, value: value)], coveredLabels: 1, truncated: false)
    }

    public func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.unsupportedPackage
    }

    public func cancel(requestID: UUID) async {}

    public func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }

    public func unload() async { judge = nil }
}
