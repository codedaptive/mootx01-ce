import Foundation
import ModelRuntimeKit

public actor SampledBackend: ModelRuntimeBackend {
    private let residentBytes: Int64?
    private let workerBytes: Int64?
    private let unloadGate: RefusalGate?
    private var samples = 0

    public init(residentBytes: Int64?, workerBytes: Int64?, unloadGate: RefusalGate? = nil) {
        self.residentBytes = residentBytes; self.workerBytes = workerBytes; self.unloadGate = unloadGate
    }
    public func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        throw RuntimeFailure.inferenceFailed
    }
    public func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.inferenceFailed
    }
    public func cancel(requestID: UUID) async {}
    public func observedMemory(now: Date) async -> RuntimeMemorySample {
        samples += 1
        return RuntimeMemorySample(residentBytes: residentBytes, workerBytes: workerBytes, sampledAt: now)
    }
    public func unload() async { await unloadGate?.wait() }
    public func samplerCalls() -> Int { samples }
}
