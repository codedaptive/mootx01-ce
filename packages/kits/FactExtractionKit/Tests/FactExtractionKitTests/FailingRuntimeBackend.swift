import Foundation
import ModelRuntimeKit

/// A test runtime backend and factory that fails with `failure`: at load when `failsLoad`, else on every request.
struct FailingRuntimeBackend: ModelRuntimeBackend, ModelRuntimeBackendFactory {
    let failure: RuntimeFailure
    var failsLoad = true
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        if failsLoad { throw failure }
        return self
    }
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw failure }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw failure }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample { .init(residentBytes: nil, workerBytes: nil, sampledAt: now) }
    func unload() async {}
}
