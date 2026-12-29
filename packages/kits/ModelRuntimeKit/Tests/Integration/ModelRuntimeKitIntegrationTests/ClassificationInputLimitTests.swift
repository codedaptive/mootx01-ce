import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

private actor CountingClassifyBackend: ModelRuntimeBackend {
    private var classifyCount = 0

    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        classifyCount += 1
        return RuntimeClassification(requestID: request.requestID,
            scores: [RuntimeScore(labelID: request.labels[0].id, value: 0.5)], coveredLabels: 1, truncated: false)
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.unsupportedPackage
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
    func classifyCalls() -> Int { classifyCount }
}

private struct CountingClassifyFactory: ModelRuntimeBackendFactory {
    let backend: CountingClassifyBackend
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { backend }
}

private func classifyOnFixture(text: String, labelIDs: [String], limit: Int) async throws
    -> (result: Result<RuntimeClassification, any Error>, backendCalls: Int) {
    let files = try PackageFiles()
    defer { files.remove() }
    let descriptor = try files.descriptor()
    let backend = CountingClassifyBackend()
    let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .worker,
        factory: CountingClassifyFactory(backend: backend))
    try await manager.register(descriptor: descriptor)
    let lease = try await manager.reserve(request: reserve("input-limit", package: descriptor.packageID, bytes: 0))
    let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
    let request = ClassificationRequest(requestID: UUID(), text: text,
        labels: labelIDs.map { RuntimeLabel(id: $0, text: $0.uppercased()) },
        multiLabel: false, taskRecipe: "fixture", limit: limit, deadline: Date(timeIntervalSinceNow: 60))
    let result: Result<RuntimeClassification, any Error>
    do { result = .success(try await manager.classify(request: request, session: session)) }
    catch { result = .failure(error) }
    await manager.release(reservation: lease)
    return (result, await backend.classifyCalls())
}

@Suite struct ClassificationInputLimitTests {
    @Test("classification text over the descriptor inputLimit is refused as requestLimitExceeded before the backend runs")
    func classificationTextOverInputLimitIsRequestLimitExceeded() async throws {
        let run = try await classifyOnFixture(text: String(repeating: "a", count: 4097), labelIDs: ["a"], limit: 1)
        #expect(throws: RuntimeFailure.requestLimitExceeded) { _ = try run.result.get() }
        #expect(run.backendCalls == 0)
    }

    @Test("classification text at exactly the descriptor inputLimit reaches the backend")
    func classificationTextAtInputLimitReachesTheBackend() async throws {
        let run = try await classifyOnFixture(text: String(repeating: "é", count: 2048), labelIDs: ["a"], limit: 1)
        #expect(throws: Never.self) { _ = try run.result.get() }
        #expect(run.backendCalls == 1)
    }

    @Test("an invalid label set is refused as inferenceFailed before the backend runs", arguments: [
        (labelIDs: [String](), limit: 1),
        (labelIDs: ["a", "b"], limit: 1),
        (labelIDs: ["a"], limit: 0),
        (labelIDs: ["a", "a"], limit: 2),
    ])
    func invalidLabelSetIsInferenceFailed(labelIDs: [String], limit: Int) async throws {
        let run = try await classifyOnFixture(text: "x", labelIDs: labelIDs, limit: limit)
        #expect(throws: RuntimeFailure.inferenceFailed) { _ = try run.result.get() }
        #expect(run.backendCalls == 0)
    }
}
